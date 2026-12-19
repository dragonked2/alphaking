#!/usr/bin/env python3
"""Measure an actual local Vale server (development only; no external target)."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import json
import math
from pathlib import Path
import re
import socket
import subprocess
from threading import Barrier
from time import perf_counter_ns


def bench(binary, protocol, clients, rounds):
    ready = Barrier(clients, timeout=8)

    def player(addr, index):
        with socket.create_connection(addr, timeout=4) as stream, stream.makefile("rb") as inbox:
            stream.settimeout(4)

            def send(cmd):
                stream.sendall(json.dumps(cmd, separators=(",", ":")).encode("ascii") + b"\n")

            def recv():
                obj = json.loads(inbox.readline(65537))
                if obj["type"] != "State":
                    raise RuntimeError(f"server refused a benchmark peer: {obj}")
                return obj["view"]

            send({"type": "Join", "version": protocol, "name": f"Bench-{index}", "school": "JadeBlade"})
            player_id = recv()["own"]
            ready.wait()
            ms = []
            for i in range(rounds + 10):
                started = perf_counter_ns()
                send({"type": "Play", "input": {"x": (1 if i % 16 < 8 else -1), "z": 0, "actions": 0}})
                view = recv()
                delta = (perf_counter_ns() - started) / 1e6
                assert view["own"] == player_id
                if i >= 10:
                    ms.append(delta)
            return ms

    with subprocess.Popen([binary, "--listen", "127.0.0.1:0"], stdout=subprocess.PIPE, text=True) as server:
        try:
            line = server.stdout.readline().strip()
            host, port = line.rsplit(" ", 1)[-1].rsplit(":", 1)
            if host != "127.0.0.1":
                raise RuntimeError("expected a local loopback listener")
            with ThreadPoolExecutor(max_workers=clients) as pool:
                results = sorted(x for p in pool.map(lambda i: player((host, int(port)), i), range(clients)) for x in p)
            return {
                "clients": clients,
                "samples": len(results),
                **{f"p{p}_ms": round(results[math.ceil(len(results) * p / 100) - 1], 3) for p in (50, 95, 99)},
            }
        finally:
            server.terminate()


if __name__ == "__main__":
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("server")
    source = Path(__file__).resolve().parents[1] / "src" / "wire.rs"
    match = re.search(r"^pub const VERSION: u32 = (\d+);", source.read_text(), re.M)
    ap.add_argument("--protocol", type=int, default=int(match[1]) if match else None)
    ap.add_argument("--clients", nargs="+", type=int, choices=range(1, 17), default=[1, 4, 16])
    ap.add_argument("--rounds", type=int, default=80)
    options = ap.parse_args()
    if options.protocol is None:
        ap.error("--protocol is required when the checkout version is unavailable")
    if not 10 <= options.rounds <= 1000:
        ap.error("--rounds must be 10..1000")
    print(json.dumps({
        "workload": "Moving clients in town; loopback request to next world snapshot",
        "notes": "Includes protocol pacing and serialization; excludes native rendering, real WAN latency and mass player capacity.",
        "protocol": options.protocol,
        "runs": [bench(options.server, options.protocol, n, options.rounds) for n in options.clients],
    }, indent=2))
