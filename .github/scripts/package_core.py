"""Makes the package that an installed app updates its core from: the library, and a signed manifest.

Usage: package_core.py <library> <version> <abi> <system>
The environment variable KEY is the private key, as base64 of PKCS #8. Needs openssl.
"""

import base64
import hashlib
import json
import os
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

library, version, abi, system = sys.argv[1:]
content = Path(library).read_bytes()
entry = Path(library).name
manifest = json.dumps(
    {
        "id": "rise-core",
        "name": "Rise core",
        "version": version,
        "abi": int(abi),
        "system": system,
        "entry": entry,
        "files": {entry: hashlib.sha256(content).hexdigest()},
    },
    indent=2,
).encode()

with tempfile.TemporaryDirectory() as folder:
    key = Path(folder, "key.der")
    key.write_bytes(base64.b64decode(os.environ["KEY"]))
    signature = subprocess.run(
        ["openssl", "dgst", "-sha256", "-keyform", "DER", "-sign", str(key)],
        input=manifest,
        stdout=subprocess.PIPE,
        check=True,
    ).stdout

name = f"rise-core-{version}-abi{abi}-{system}.zip"
with zipfile.ZipFile(name, "w", zipfile.ZIP_DEFLATED) as package:
    package.writestr("manifest.json", manifest)
    package.writestr("signature.sig", signature)
    package.writestr(entry, content)
print(f"Made {name}.")
