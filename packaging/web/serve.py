#!/usr/bin/env python3
"""Serves the web version of Nana's Puzzle Search: python3 serve.py [port]   (default 8771)
Only reads the "site" folder beside it. Browsers are told to check for a newer copy
each time, and everything but the pictures is sent compressed."""
import functools, gzip, http.server, os, sys

SITE = os.path.join(os.path.dirname(os.path.abspath(__file__)), "site")
SMALLER = (".wasm", ".js", ".html", ".webmanifest", ".txt", ".json", ".ttf")
TYPES = {".wasm": "application/wasm", ".webmanifest": "application/manifest+json", ".js": "text/javascript", ".html": "text/html; charset=utf-8", ".apk": "application/vnd.android.package-archive", ".ttf": "font/ttf"}

@functools.lru_cache(maxsize=64)
def packed(path, changed, size):
    with open(path, "rb") as f:
        return gzip.compress(f.read(), 9)

class Handler(http.server.SimpleHTTPRequestHandler):
    extensions_map = {**http.server.SimpleHTTPRequestHandler.extensions_map, **TYPES}
    protocol_version = "HTTP/1.1"
    timeout = 30

    def end_headers(self):
        self.send_header("Cache-Control", "no-cache")
        self.send_header("X-Content-Type-Options", "nosniff")
        super().end_headers()

    def list_directory(self, path):
        self.send_error(404)

    def do_GET(self):
        path = self.translate_path(self.path)
        if os.path.isdir(path):
            if not self.path.split("?")[0].endswith("/"):
                return super().do_GET()  # sends the browser to the address with the slash
            path = os.path.join(path, "index.html")
        if not path.endswith(SMALLER) or not os.path.isfile(path) or "gzip" not in self.headers.get("Accept-Encoding", ""):
            return super().do_GET()
        st = os.stat(path)
        body = packed(path, st.st_mtime_ns, st.st_size)
        self.send_response(200)
        self.send_header("Content-Type", self.guess_type(path))
        self.send_header("Content-Encoding", "gzip")
        self.send_header("Vary", "Accept-Encoding")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *a):
        pass

if __name__ == "__main__":
    port = int(sys.argv[1]) if len(sys.argv) > 1 else 8771
    http.server.ThreadingHTTPServer(("", port), functools.partial(Handler, directory=SITE)).serve_forever()
