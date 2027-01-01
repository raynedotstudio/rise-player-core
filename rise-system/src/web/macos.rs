//! `WKWebView`. It belongs to the main thread, so the app has to run its main loop.

use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use block2::RcBlock;
use dispatch2::DispatchQueue;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{define_class, msg_send, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSBackingStoreType, NSPanel, NSWindowCollectionBehavior, NSWindowLevel, NSWindowStyleMask,
};
use objc2_foundation::{
    NSError, NSJSONSerialization, NSJSONWritingOptions, NSPoint, NSRect, NSSize, NSString,
    NSURLRequest, NSURL,
};
use objc2_web_kit::{
    WKAudiovisualMediaTypes, WKInactiveSchedulingPolicy, WKNavigation, WKNavigationDelegate,
    WKScriptMessage, WKScriptMessageHandler, WKUserContentController, WKUserScript,
    WKUserScriptInjectionTime, WKWebView, WKWebViewConfiguration,
};
use rise_core::streaming::client::Order;
use rise_core::streaming::model::Provider;

use super::{Done, Happened, Listener};

/// `WebKit` has nothing to set here.
pub const ARGUMENTS: &str = "";
/// The services turn away a browser without these.
const USER_AGENT_ENDS_IN: &str = "Version/18.0 Safari/605.1.15";
/// What the services' scripts post their messages to.
const HANDLER: &str = "rise";
/// Another page took over, which `WebKit` calls an error.
const CANCELLED: isize = -999;

thread_local! {
    // Only used on the main thread.
    static OPEN: RefCell<HashMap<(u64, Provider), View>> = RefCell::default();
}

/// The views, which are kept on the main thread under a number.
pub struct Views {
    number: u64,
    listener: Listener,
}

impl fmt::Debug for Views {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Views").finish_non_exhaustive()
    }
}

impl Drop for Views {
    fn drop(&mut self) {
        let number = self.number;
        DispatchQueue::main().exec_async(move || {
            OPEN.with_borrow_mut(|open| open.retain(|(owner, _), _| *owner != number));
        });
    }
}

impl Views {
    /// `WebKit` keeps the cookies of an app in a folder of its own.
    pub fn new(_folder: PathBuf, listener: Listener) -> Self {
        static NUMBER: AtomicU64 = AtomicU64::new(1);
        Self {
            number: NUMBER.fetch_add(1, Ordering::Relaxed),
            listener,
        }
    }

    pub fn order(&self, provider: Provider, order: Order, done: Done) {
        let (key, listener) = ((self.number, provider), self.listener.clone());
        DispatchQueue::main().exec_async(move || {
            let Some(main) = MainThreadMarker::new() else {
                return done(Err("This is not the main thread.".into()));
            };
            match order {
                Order::Start { url, script } => {
                    let view = View::open(main, provider, listener, &script);
                    let gone = view.go(&url);
                    OPEN.with_borrow_mut(|open| open.insert(key, view));
                    done(gone);
                }
                Order::Close => {
                    OPEN.with_borrow_mut(|open| open.remove(&key));
                    done(Ok(()));
                }
                Order::Go { url } => done(match page(key) {
                    Some(page) => go(&page, &url),
                    None => Ok(()),
                }),
                Order::Run { script, .. } => match page(key) {
                    Some(page) => run(&page, &script, done),
                    None => done(Ok(())),
                },
            }
        });
    }
}

fn page(key: (u64, Provider)) -> Option<Retained<WKWebView>> {
    OPEN.with_borrow(|open| open.get(&key).map(|view| view.page.clone()))
}

struct Told {
    provider: Provider,
    listener: Listener,
}

define_class!(
    // SAFETY: NSObject may be subclassed, and nothing here needs dropping by hand.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "RiseWebPageFollower"]
    #[ivars = Told]
    struct Follower;

    // SAFETY: the protocol has no rules of its own.
    unsafe impl NSObjectProtocol for Follower {}

    // SAFETY: the methods have the signatures the protocol asks for.
    unsafe impl WKNavigationDelegate for Follower {
        #[unsafe(method(webView:didFinishNavigation:))]
        fn loaded(&self, page: &WKWebView, _navigation: Option<&WKNavigation>) {
            // SAFETY: on the main thread.
            let url = unsafe { page.URL() }.and_then(|url| url.absoluteString());
            let url = url.map(|url| url.to_string()).unwrap_or_default();
            self.tell(Happened::Loaded { url });
        }

        #[unsafe(method(webView:didFailProvisionalNavigation:withError:))]
        fn failed_early(
            &self,
            _page: &WKWebView,
            _navigation: Option<&WKNavigation>,
            error: &NSError,
        ) {
            self.failed(error);
        }

        #[unsafe(method(webView:didFailNavigation:withError:))]
        fn failed_late(
            &self,
            _page: &WKWebView,
            _navigation: Option<&WKNavigation>,
            error: &NSError,
        ) {
            self.failed(error);
        }

        #[unsafe(method(webViewWebContentProcessDidTerminate:))]
        fn ended(&self, _page: &WKWebView) {
            let why = "The browser closed unexpectedly.".into();
            self.tell(Happened::Lost { why });
        }
    }

    // SAFETY: the method has the signature the protocol asks for.
    unsafe impl WKScriptMessageHandler for Follower {
        #[unsafe(method(userContentController:didReceiveScriptMessage:))]
        fn said(&self, _controller: &WKUserContentController, message: &WKScriptMessage) {
            // SAFETY: on the main thread. Only what can be JSON is turned into it.
            let (source, json) = unsafe {
                let source = message.frameInfo().request().URL();
                let body = message.body();
                let json = NSJSONSerialization::isValidJSONObject(&body).then(|| {
                    NSJSONSerialization::dataWithJSONObject_options_error(
                        &body,
                        NSJSONWritingOptions::empty(),
                    )
                });
                (source.and_then(|url| url.absoluteString()), json)
            };
            let (Some(source), Some(Ok(json))) = (source, json) else {
                return;
            };
            if let Ok(message) = serde_json::from_slice(&json.to_vec()) {
                let source = source.to_string();
                self.tell(Happened::Said { source, message });
            }
        }
    }
);

impl Follower {
    fn new(main: MainThreadMarker, told: Told) -> Retained<Self> {
        let this = Self::alloc(main).set_ivars(told);
        // SAFETY: NSObject's own initialiser.
        unsafe { msg_send![super(this), init] }
    }

    fn failed(&self, error: &NSError) {
        if error.code() != CANCELLED {
            let why = error.localizedDescription();
            let why = format!("Its page could not be loaded: {why}");
            self.tell(Happened::Lost { why });
        }
    }

    fn tell(&self, happened: Happened) {
        let told = self.ivars();
        (told.listener)(told.provider, happened);
    }
}

struct View {
    page: Retained<WKWebView>,
    /// Where the page is seen, in `WebKit`'s eyes.
    window: Retained<NSPanel>,
    /// The page does not keep the one it tells.
    _follower: Retained<Follower>,
}

impl Drop for View {
    fn drop(&mut self) {
        // SAFETY: on the main thread, where the views are kept.
        unsafe {
            self.page.stopLoading();
            self.page.setNavigationDelegate(None);
            // The controller keeps its handler, and the sound would go on without this.
            let controller = self.page.configuration().userContentController();
            controller.removeScriptMessageHandlerForName(&NSString::from_str(HANDLER));
        }
        let _ = go(&self.page, "about:blank");
        self.page.removeFromSuperview();
        self.window.close();
    }
}

impl View {
    fn open(main: MainThreadMarker, provider: Provider, listener: Listener, script: &str) -> Self {
        let follower = Follower::new(main, Told { provider, listener });
        // SAFETY: on the main thread, with objects that were just made.
        let page = unsafe {
            let controller = WKUserContentController::new(main);
            controller.addScriptMessageHandler_name(
                ProtocolObject::from_ref(&*follower),
                &NSString::from_str(HANDLER),
            );
            controller.addUserScript(
                &WKUserScript::initWithSource_injectionTime_forMainFrameOnly(
                    WKUserScript::alloc(main),
                    &NSString::from_str(script),
                    WKUserScriptInjectionTime::AtDocumentStart,
                    false,
                ),
            );
            let settings = WKWebViewConfiguration::new(main);
            settings.setUserContentController(&controller);
            // Songs start from the app, not from a click in the page.
            settings.setMediaTypesRequiringUserActionForPlayback(WKAudiovisualMediaTypes::empty());
            // Nor does it rest while the app waits for a song.
            settings
                .preferences()
                .setInactiveSchedulingPolicy(WKInactiveSchedulingPolicy::None);
            settings.setApplicationNameForUserAgent(Some(&NSString::from_str(USER_AGENT_ENDS_IN)));
            let place = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0));
            let page =
                WKWebView::initWithFrame_configuration(WKWebView::alloc(main), place, &settings);
            page.setNavigationDelegate(Some(ProtocolObject::from_ref(&*follower)));
            page
        };
        let window = window_for(main, &page);
        Self {
            page,
            window,
            _follower: follower,
        }
    }

    fn go(&self, url: &str) -> Result<(), String> {
        go(&self.page, url)
    }
}

/// `WebKit` loads no song in a page that nobody can see, and lets its clocks tick once a second. So
/// the page has a window of a single point, which is clear, takes no clicks and is on every desktop.
fn window_for(main: MainThreadMarker, page: &WKWebView) -> Retained<NSPanel> {
    /// Above the menu bar, where no other window covers it.
    const ON_TOP: NSWindowLevel = 25;
    let place = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0));
    // SAFETY: on the main thread, and it is kept by whoever gets it, so closing must not let it go.
    let window = unsafe {
        let window = NSPanel::initWithContentRect_styleMask_backing_defer(
            NSPanel::alloc(main),
            place,
            NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel,
            NSBackingStoreType::Buffered,
            false,
        );
        window.setReleasedWhenClosed(false);
        window
    };
    window.setAlphaValue(0.0);
    window.setHasShadow(false);
    window.setIgnoresMouseEvents(true);
    window.setExcludedFromWindowsMenu(true);
    window.setHidesOnDeactivate(false);
    window.setCanHide(false);
    window.setLevel(ON_TOP);
    window.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::Stationary
            | NSWindowCollectionBehavior::IgnoresCycle
            | NSWindowCollectionBehavior::FullScreenAuxiliary,
    );
    window.setContentView(Some(page));
    window.orderFrontRegardless();
    window
}

fn go(page: &WKWebView, url: &str) -> Result<(), String> {
    let address = NSURL::URLWithString(&NSString::from_str(url));
    let address = address.ok_or_else(|| format!("{url} is not an address."))?;
    // SAFETY: on the main thread.
    unsafe { page.loadRequest(&NSURLRequest::requestWithURL(&address)) };
    Ok(())
}

fn run(page: &WKWebView, script: &str, done: Done) {
    let done = RefCell::new(Some(done));
    let finished = RcBlock::new(move |_: *mut AnyObject, error: *mut NSError| {
        let Some(done) = done.take() else { return };
        // SAFETY: null, or an error that is there during the call.
        let error = unsafe { error.as_ref() };
        done(error.map_or(Ok(()), |error| {
            Err(error.localizedDescription().to_string())
        }));
    });
    // `WebKit` calls it an error when a script ends in something it cannot hand over, such as the
    // promise of a player that starts a song, though the script has run. So it ends in nothing.
    let script = NSString::from_str(&format!("{script}\n;undefined"));
    // SAFETY: on the main thread.
    unsafe { page.evaluateJavaScript_completionHandler(&script, Some(&finished)) };
}
