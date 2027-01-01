/*
 * What Rise Player for macOS and its extensions hand each other as objects, beside the JSON of
 * rise_extension.h. Everything in here is only for the main thread.
 *
 * An extension gives the player objects with `attach_view`. Most of them are made when they are needed: the
 * player invokes a request such as `lyrics.panel`, and the extension attaches the answer to the slot of the
 * same name before it completes the request. What each slot takes:
 *
 *   lyrics.panel                   NSViewController
 *   devices.page                   the `controller` of a player.songList
 *   visualiser.view                NSView
 *   lyrics.menu, lyrics.text       NSMenu
 *   *.settings                     NSArray of id<RiseSettingsGroup>
 *
 * The player gives these to `take`:
 *
 *   core.settings                  RiseSettings *, of rise_core.h
 *   core.lyricsClock               RiseLyricsClock *, of rise_core.h. It follows what plays
 *   player.activities              id<RiseActivities>
 *   player.songList                id<RiseSongList>, a new one each time, retained for the caller
 *   player.pictures                id<RisePictures>
 *   player.window                  NSWindow *, the main one, or null
 *   player.frontWindow             NSWindow *, the one a sheet belongs to now, or null
 */

#ifndef RISE_EXTENSION_MAC_H
#define RISE_EXTENSION_MAC_H

#import <AppKit/AppKit.h>

NS_ASSUME_NONNULL_BEGIN

/// A control of a row in Settings.
@protocol RiseSettingsControl <NSObject>
@property (readonly, strong) NSView *view;
/// Has it show what the setting is now.
- (void)sync;
@end

@protocol RiseSettingsRow <NSObject>
@property (readonly, copy) NSString *title;
@property (readonly, copy) NSString *details;
/// Other words it can be searched for by.
@property (readonly, copy) NSString *words;
/// The settings it changes. Those with a colon are the extension's own.
@property (readonly, copy) NSArray<NSString *> *keys;
/// Under its title rather than beside it.
@property (readonly) BOOL isWide;
@property (readonly) BOOL isEnabled;
@property (readonly) BOOL isShown;
- (id<RiseSettingsControl>)makeControl;
@end

@protocol RiseSettingsGroup <NSObject>
@property (readonly, copy) NSString *title;
@property (readonly, copy) NSString *note;
@property (readonly, copy) NSArray<id<RiseSettingsRow>> *rows;
@end

/// Something that takes a while, in the Activity window. May be told and asked from any thread.
@protocol RiseJob <NSObject>
/// Whether the listener wants it to end.
@property (readonly) BOOL isStopped;
/// `percent` is null while it can't be told.
- (void)tell:(NSString *)detail percent:(nullable NSNumber *)percent;
/// With the files that it can show in Finder.
- (void)finish:(NSString *)message reveal:(NSArray<NSString *> *)files;
- (void)fail:(NSString *)message;
@end

@protocol RiseActivities <NSObject>
/// `symbol` is the name of an SF Symbol.
- (id<RiseJob>)start:(NSString *)title symbol:(NSString *)symbol;
@end

/// Covers, and stills of videos, as the player has them.
@protocol RisePictures <NSObject>
- (void)pictureFor:(NSString *)path large:(BOOL)large then:(void (^)(NSImage *_Nullable picture))then;
@end

/// The player's list of songs, with a header of the extension's own. Songs are dictionaries with `title`,
/// `artist`, `path`, `durationMs` and `isVideo`.
@protocol RiseSongList <NSObject>
@property (readonly, strong) NSViewController *controller;
/// The rows that are selected. Empty for none.
@property (readonly, copy) NSIndexSet *selection;
/// Called once, before its view is made: for the header.
@property (copy, nullable) void (^willLoad)(void);
/// Called each time the page is opened or asked to read again.
@property (copy, nullable) void (^reload)(void);
/// A double click on a row. Returns NO to have the song played.
@property (copy, nullable) BOOL (^open)(NSInteger row);
@property (copy, nullable) NSMenu *_Nullable (^menu)(NSInteger row);
/// Called once its view is made, to put it into another, such as one that takes files. Returns that.
@property (copy, nullable) NSView * (^wrap)(NSView *list);
/// What the page is called in "Search in …". Null when there is nothing to search.
@property (copy, nullable) NSString *findsIn;
- (void)setHeader:(NSView *)header height:(CGFloat)height;
/// Shows these, or `empty` when there are none.
- (void)show:(NSArray<NSDictionary<NSString *, id> *> *)songs empty:(NSView *)empty;
- (void)playFrom:(NSInteger)row;
/// What the player can do with files that are in no library: play them next, add them to a playlist.
- (NSArray<NSMenuItem *> *)itemsFor:(NSArray<NSString *> *)paths;
@end

NS_ASSUME_NONNULL_END

#endif
