#!/usr/bin/env python3
"""Ukur kemulusan Zap terhadap batas di bagian 4 docs/zap-prd-roadmap.md.

Pakai: python3 scripts/measure.py

Zap dijalankan di terminal semu 130x38 dengan data sementara dan server lokal, jadi
~/.zap tidak tersentuh. Keluar dengan kode 1 kalau ada batas yang terlewati.
"""

import fcntl
import json
import os
import pty
import select
import signal
import statistics
import struct
import subprocess
import sys
import tempfile
import termios
import threading
import time
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
COLUMNS, ROWS = 130, 38
OPENINGS = 30
KEYS = 300
# Satu gambar ulang dianggap selesai kalau tidak ada output lagi selama ini.
QUIET = 0.004
TIMEOUT = 10


def big_json():
    """JSON yang ukurannya setelah dirapikan minimal 1 MB."""
    items = []
    size = 0
    while size < 1024 * 1024:
        item = {"id": len(items), "nama": "Budi Santoso", "kota": "Kendari — é", "aktif": True}
        size += len(json.dumps(item, indent=4, ensure_ascii=False).encode())
        items.append(item)
    return json.dumps(items, ensure_ascii=False).encode()


class Handler(BaseHTTPRequestHandler):
    body = big_json()

    def do_GET(self):
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(self.body)))
        self.end_headers()
        self.wfile.write(self.body)

    def log_message(self, *args):
        pass


class Zap:
    def __init__(self, binary, home):
        self.output = b""
        env = {**os.environ, "HOME": str(home), "ZAP_HOME": str(home), "TERM": "xterm-256color"}
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", ROWS, COLUMNS, 0, 0))
        self.master = master
        self.started = time.perf_counter()
        self.process = subprocess.Popen(
            [binary], stdin=slave, stdout=slave, stderr=slave, env=env, start_new_session=True
        )
        os.close(slave)

    def read(self, timeout):
        """Tambah output yang sudah tersedia. False kalau tidak ada dalam `timeout` detik."""
        if not select.select([self.master], [], [], timeout)[0]:
            return False
        self.output += os.read(self.master, 1 << 16)
        return True

    def wait_for(self, text):
        """Tunggu `text` muncul, lalu kembalikan waktunya."""
        deadline = time.perf_counter() + TIMEOUT
        while text.encode() not in self.output:
            if not self.read(max(0, deadline - time.perf_counter())):
                raise SystemExit(f"Tidak muncul di layar: {text}\n{self.output[-500:]!r}")
        seen = time.perf_counter()
        self.settle()
        return seen

    def settle(self):
        while self.read(0.05):
            pass
        self.output = b""

    def press(self, key):
        """Milidetik dari tombol ditekan sampai potongan terakhir gambar ulangnya."""
        self.output = b""
        started = time.perf_counter()
        os.write(self.master, key.encode())
        if not self.read(TIMEOUT):
            raise SystemExit(f"Tidak ada gambar ulang setelah tombol {key!r}")
        last = time.perf_counter()
        while self.read(QUIET):
            last = time.perf_counter()
        return (last - started) * 1000

    def memory_mb(self):
        rss = subprocess.check_output(["ps", "-o", "rss=", "-p", str(self.process.pid)])
        return int(rss) / 1024

    def close(self):
        if self.process.poll() is None:
            self.process.send_signal(signal.SIGKILL)
        self.process.wait()
        os.close(self.master)


def p95(samples):
    return statistics.quantiles(samples, n=100, method="inclusive")[94]


def write_data(home, port):
    body = json.dumps({f"kolom_{n}": f"nilai {n}" for n in range(50)}, indent=2)
    collection = {
        f"request-{n:03}": {
            "method": "POST",
            "url": f"{{{{host}}}}/api/item/{n}",
            "headers": ["Content-Type: application/json", "Authorization: Bearer {{token}}"],
            "body": body,
        }
        for n in range(99)
    }
    # Urutan pertama, supaya langsung terpilih di Collection.
    collection["besar"] = {
        "method": "GET",
        "url": f"http://127.0.0.1:{port}/",
        "headers": ["Content-Type: application/json"],
        "body": body,
    }
    (home / "request.json").write_text(json.dumps(collection))
    environments = [{"name": "dev", "vars": {"host": "http://127.0.0.1", "token": "x"}}]
    (home / "environment.json").write_text(json.dumps(environments))


def measure(binary, home):
    openings = []
    memory = []
    for _ in range(OPENINGS):
        zap = Zap(binary, home)
        # Status bar digambar paling akhir.
        openings.append((zap.wait_for(" keluar") - zap.started) * 1000)
        memory.append(zap.memory_mb())
        zap.close()

    zap = Zap(binary, home)
    zap.wait_for(" keluar")
    # Buka request pertama, lalu ukur mengetik di URL bar, di body, dan pindah fokus.
    zap.press("\t")
    zap.press("\r")
    zap.press("\x1b[Z")
    typing = [zap.press("abcdefghij"[n % 10]) for n in range(KEYS)]
    for _ in range(KEYS):
        os.write(zap.master, b"\x7f")
    zap.settle()
    for _ in range(3):
        zap.press("\t")
    typing += [zap.press("abcdefghij"[n % 10]) for n in range(KEYS)]
    focus = [zap.press("\t") for _ in range(KEYS)]

    # KEYS kelipatan lima, jadi fokus kembali ke editor body.
    zap.press("\x0a")
    zap.wait_for("200 OK")
    zap.press("\t")
    scroll = [zap.press("j") for _ in range(KEYS)]
    after_response = zap.memory_mb()
    zap.close()

    return [
        ("Waktu buka, 100 request (median)", statistics.median(openings), "ms", 50),
        ("Waktu buka, 100 request (terlama)", max(openings), "ms", 50),
        ("Mengetik di URL dan body (p95)", p95(typing), "ms", 5),
        ("Pindah fokus (p95)", p95(focus), "ms", 5),
        ("Scroll response 1 MB (p95)", p95(scroll), "ms", 16),
        ("Memori saat diam (terbesar)", max(memory), "MB", 20),
        ("Memori setelah response 1 MB", after_response, "MB", None),
    ]


def main():
    subprocess.run(["cargo", "build", "--release", "--quiet"], cwd=ROOT, check=True)
    metadata = subprocess.check_output(
        ["cargo", "metadata", "--no-deps", "--format-version", "1"], cwd=ROOT
    )
    binary = Path(json.loads(metadata)["target_directory"]) / "release" / "zap"

    server = HTTPServer(("127.0.0.1", 0), Handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    with tempfile.TemporaryDirectory() as folder:
        home = Path(folder)
        write_data(home, server.server_port)
        results = measure(str(binary), home)

    failed = False
    print("| Ukuran | Hasil | Batas |\n|---|---|---|")
    for name, value, unit, limit in results:
        over = limit is not None and value >= limit
        failed |= over
        bound = f"di bawah {limit} {unit}" if limit else "tidak ada"
        print(f"| {name} | {value:.1f} {unit}{' (terlewati)' if over else ''} | {bound} |")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
