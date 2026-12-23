from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import urlsplit


class StatsHandler(SimpleHTTPRequestHandler):
    def __init__(self, *args):
        super().__init__(*args, directory="public")

    def do_GET(self):
        if urlsplit(self.path).path == "/callback":
            self.path = "/index.html"
        super().do_GET()

    def log_request(self, code="-", size="-"):
        # OAuth callback queries contain a single-use authorization code.
        self.log_message("%s %s", self.command, code)


if __name__ == "__main__":
    ThreadingHTTPServer(("127.0.0.1", 4200), StatsHandler).serve_forever()
