#!/usr/bin/env python3
"""Type commands into a Pumpkin console that is a TTY, the way Wings runs it on a node.

With a TTY Pumpkin reads the console through rustyline, whose hinter asks the command tree for
suggestions on every key. A piped stdin (the older lab runs) skips all of that, which is how
Basics 0.2.0 (then named Nexus) shipped a server crash: a WASM command with its own suggestions panics Pumpkin 0.2.2
there ("there is no reactor running").

Usage: console-smoke.py <server-dir> <command> [<command> ...]
Env:   SMOKE_NETWORK (docker network, default none), SMOKE_TZ (default Asia/Bangkok),
       SMOKE_LIMIT (seconds before the run is cut off, default 150)
       SMOKE_VERSION (verify the live status file of every plugin, then check cleanup)
Prints the console without colour codes. Exit 0 = no panic, no unknown command, and the server
stopped on our `stop`; 1 otherwise.
"""
import json
import os
from pathlib import Path
import pty
import re
import select
import sys
import time

IMAGE = "ghcr.io/parkervcp/yolks:debian"
# seconds in total; `timeout --foreground` inside the container ends a stuck server
LIMIT = int(os.environ.get("SMOKE_LIMIT", "150"))


def main() -> int:
    if len(sys.argv) < 3:
        print(__doc__)
        return 2
    srv, cmds = os.path.abspath(sys.argv[1]), sys.argv[2:]
    argv = [
        "docker", "run", "--rm", "-it", "--network", os.environ.get("SMOKE_NETWORK", "none"),
        "--user", f"{os.getuid()}:{os.getgid()}", "--cpus", "2", "--memory", "2g",
        "-e", "TZ=" + os.environ.get("SMOKE_TZ", "Asia/Bangkok"),
        "-v", f"{srv}:/home/container",
        "-e", f"STARTUP=timeout --foreground -s INT {LIMIT - 20} ./pumpkin", IMAGE,
    ]
    pid, fd = pty.fork()
    if pid == 0:
        os.execvp(argv[0], argv)
    buf = b""
    started = time.time()
    queue = list(cmds) + ["stop"]
    next_at = None
    sent_stop = False
    version = os.environ.get("SMOKE_VERSION")
    plugins = Path(srv) / "plugins"
    ids = {p.stem for p in plugins.glob("*.wasm")}
    if (plugins / "libpregen.so").is_file():
        ids.add("pregen")
    status = {key: plugins / "data" / key / "status.json" for key in ids}
    bad_status = set(ids) if version else set()
    alive = True
    while alive and time.time() - started < LIMIT:
        ready, _, _ = select.select([fd], [], [], 0.2)
        if ready:
            try:
                chunk = os.read(fd, 65536)
            except OSError:
                chunk = b""
            if not chunk:
                alive = False
                break
            buf += chunk
        if next_at is None and b"Server is now running" in buf:
            next_at = time.time() + 2.0
        if next_at is not None and queue and time.time() >= next_at:
            if b"panicked" in buf:
                queue.clear()
                continue
            if version and bad_status:
                for key in list(bad_status):
                    try:
                        state = json.loads(status[key].read_bytes())
                        if state.get("version") == version and state.get("loaded_at"):
                            bad_status.remove(key)
                    except (ValueError, OSError, AttributeError):
                        pass
            cmd = queue.pop(0)
            sent_stop = cmd == "stop"
            # One key at a time, like a person: the hinter runs after every key
            for ch in cmd:
                os.write(fd, ch.encode())
                time.sleep(0.03)
            os.write(fd, b"\r")
            # Give even a command completed on the next server tick time to print.
            next_at = time.time() + 0.7
    try:
        os.waitpid(pid, os.WNOHANG if alive else 0)
    except ChildProcessError:
        pass
    text = re.sub(r"\x1b\[[0-9;?]*[a-zA-Z]", "", buf.decode("utf-8", "replace")).replace("\r", "")
    noise = re.compile(
        r"Saving level|Joining \d+ threads|Flushing|schedule: waiting|Saving chunks|Report issues"
        r"|for community support|Donating|embedded|Loading minecraft|heavy development")
    print("\n".join(line[:260] for line in text.split("\n") if line.strip() and not noise.search(line)))
    panicked = bool(re.search(r"panicked|wasm trap|failed to (?:load|initialize) plugin|error while executing at wasm", text, re.I))
    clean_exit = "The server has stopped" in text and "All plugins unloaded successfully" in text
    unknown = "Unknown or incomplete command" in text
    print(f"--- panic={panicked} unknown_command={unknown} stop_sent={sent_stop} exited={not alive} "
          f"secs={time.time() - started:.0f}")
    if version:
        stale = sorted(key for key, path in status.items() if path.exists())
        print(f"--- status {len(ids) - len(bad_status)}/{len(ids)} valid, missing={sorted(bad_status)}, stale={stale}")
        if stale or bad_status:
            return 1
    return 0 if sent_stop and clean_exit and not alive and not panicked and not unknown else 1


if __name__ == "__main__":
    sys.exit(main())
