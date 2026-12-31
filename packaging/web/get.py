#!/usr/bin/env python3
"""get.py OUT: the download page (site/get/), with this version's packages from dist/."""
import hashlib, html, os, re, shutil, sys

os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
out = sys.argv[1]
V = re.search(r'^version = "(.*)"', open("Cargo.toml").read(), re.M)[1]
ITEMS = [
    ("Windows", "Windows 10 and 11", [(f"Nanas-Puzzle-Search-{V}-windows-setup.exe", "Installer"), (f"Nanas-Puzzle-Search-{V}-windows-portable.zip", "No install, just unzip")]),
    ("Android", "Phones and tablets", [(f"Nanas-Puzzle-Search-{V}-android.apk", "App file")]),
    ("Fedora", "And others that use RPM", [(f"newshound-{V}-1.x86_64.rpm", "Package")]),
    ("Debian and Ubuntu", "Mint and Pop!_OS too", [(f"newshound_{V}_amd64.deb", "Package")]),
    ("Arch Linux", "Manjaro and EndeavourOS too", [(f"newshound-{V}-1-x86_64.pkg.tar.zst", "Package")]),
    ("Any other Linux", "64-bit PC", [(f"newshound-{V}-linux-x86_64.tar.gz", "Plain archive")]),
]
missing = [f for _, _, fs in ITEMS for f, _ in fs if not os.path.isfile(f"dist/{f}")]
if missing:
    sys.exit("run packaging/build-all.sh first, dist/ has no " + ", ".join(missing))
shutil.rmtree(out, ignore_errors=True)
os.makedirs(out)
sums, cards = [], []
for name, who, files in ITEMS:
    links = ""
    for f, what in files:
        shutil.copy2(f"dist/{f}", out)
        d = open(f"dist/{f}", "rb").read()
        sums.append(f"{hashlib.sha256(d).hexdigest()}  {f}")
        links += f'<a href="{f}" download><b>{what}</b><span>{len(d) / 1e6:.0f} MB</span></a>'
    cards.append(f"<section><h2>{html.escape(name)}</h2><p>{html.escape(who)}</p>{links}</section>")
for f in ("UnifrakturCook-Bold", "AbrilFatface-Regular", "OldStandard-Regular", "OldStandard-Italic"):
    shutil.copy(f"assets/{f}.ttf", out)
shutil.copy("packaging/icons/64.png", out + "/icon.png")
open(out + "/SHA256SUMS.txt", "w").write("\n".join(sums) + "\n")
page = open("packaging/web/get.html").read()
for k, v in (("VERSION", V), ("CARDS", "\n".join(cards)), ("SUMS", "\n".join(sums))):
    page = page.replace(f"@{k}@", v)
open(out + "/index.html", "w").write(page)
