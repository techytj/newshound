#!/usr/bin/env python3
"""edition.py SITE VERSION: write SITE/edition.json, the list of files (with checksums)
that a device downloads and checks before it changes to a new version."""
import hashlib, json, os, sys

site, version = sys.argv[1:3]
skip = ("sw.js", "edition.json")
names = sorted(f for f in os.listdir(site) if os.path.isfile(f"{site}/{f}") and f not in skip and not f.startswith("OFL"))
data = {f: open(f"{site}/{f}", "rb").read() for f in names}
files = {f: hashlib.sha256(d).hexdigest() for f, d in data.items()}
build = hashlib.sha256(json.dumps(files, sort_keys=True).encode()).hexdigest()[:12]
with open(f"{site}/edition.json", "w") as f:
    json.dump({"version": version, "build": build, "page": "get/", "bytes": sum(map(len, data.values())), "files": files}, f, indent=1)
print("edition", version, build)
