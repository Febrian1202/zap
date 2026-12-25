"""Local HTTP stub for TUI checks. Usage: stub.py PORT_FILE"""

import json
import os
import sys
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer


class Handler(BaseHTTPRequestHandler):
    def reply(self):
        size = int(self.headers.get("Content-Length") or 0)
        body = self.rfile.read(size).decode("utf-8", "replace")
        status, content_type = 200, "application/json"

        if self.path == "/long":
            content_type = "text/plain"
            lines = [f"line {n}" for n in range(1, 201)]
            text = "\n".join(["wide " + "x" * 300 + " end", *lines])
        else:
            if self.path == "/slow":
                time.sleep(3)
            if self.path == "/error":
                status = 500
            text = json.dumps(
                {
                    "method": self.command,
                    "path": self.path,
                    "headers": dict(self.headers),
                    "body": body,
                }
            )

        data = text.encode()
        self.send_response(status)
        self.send_header("Content-Type", content_type)
        self.send_header("Content-Length", str(len(data)))
        self.send_header("Set-Cookie", "session=a81f; HttpOnly")
        self.send_header("Set-Cookie", "theme=dark; Path=/")
        self.end_headers()
        if self.command != "HEAD":
            self.wfile.write(data)

    do_GET = do_POST = do_PUT = do_DELETE = do_PATCH = do_HEAD = do_OPTIONS = reply


server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
port_file = sys.argv[1]
with open(port_file + ".tmp", "w") as f:
    f.write(str(server.server_port))
os.replace(port_file + ".tmp", port_file)
server.serve_forever()
