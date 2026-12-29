#!/usr/bin/env python3
"""Install a tested release without changing files referenced by an older manifest."""
import fcntl
import hashlib
import json
import os
from pathlib import Path
import re
import sys
import tempfile
import time


def details(path):
    data = path.read_bytes()
    if not data:
        raise ValueError(f"empty artifact {path.name}")
    return {"size": len(data), "sha256": hashlib.sha256(data).hexdigest()}


def install(source, dest, expected):
    if dest.exists():
        return  # verified below, never replace a file an active reader may be using
    with tempfile.NamedTemporaryFile(dir=dest.parent, prefix=".install-") as out:
        out.write(source.read_bytes())
        os.fchmod(out.fileno(), 0o644)
        out.flush()
        os.fsync(out.fileno())
        if details(Path(out.name)) != expected:
            raise ValueError(f"{source.name} changed during install")
        # An interrupted write cannot leave a partial final file behind.
        os.link(out.name, dest)


def publish(root, source, tag, version, ids, catalog_only):
    if not re.fullmatch(r"\d+\.\d+\.\d+\+[\d.]+-[\d.]+", tag) or not re.fullmatch(r"\d+\.\d+\.\d+", version):
        raise ValueError("invalid tag or version")
    if not ids or len(set(ids)) != len(ids) or not all(re.fullmatch("[a-z0-9_]+", name) for name in ids):
        raise ValueError("invalid plugin list")
    if "pregen" in ids or ("voice" in ids) == catalog_only:
        raise ValueError("unexpected plugin selection")
    names = {key: key + ".wasm" for key in ids}
    names["pregen"] = "libpregen.so"
    verified = {key: details(source / name) for key, name in names.items()}
    digest = hashlib.sha256(json.dumps(verified, sort_keys=True).encode()).hexdigest()
    folder = Path(tag) / f"{version}-{digest[:16]}"
    target = root / folder
    manifest = root / "manifest.json"
    root.mkdir(parents=True, exist_ok=True)
    # Serialize the read/modify/write across simultaneous releases, including different tags.
    fd = os.open(root, os.O_RDONLY | os.O_DIRECTORY)
    try:
        fcntl.flock(fd, fcntl.LOCK_EX)
        data = json.loads(manifest.read_bytes()) if manifest.exists() else {}
        builds = data.setdefault("builds", {})
        entry = {}
        if catalog_only and "voice" in builds.get(tag, {}):
            entry["voice"] = builds[tag]["voice"]
        target.mkdir(parents=True, exist_ok=True)
        for key, name in names.items():
            path = target / name
            install(source / name, path, verified[key])
            entry[key] = {"file": str(folder / name), **verified[key], "version": version}
        for key, meta in entry.items():
            path = root / meta["file"]
            if not path.resolve().is_relative_to(root.resolve()) or details(path) != {k: meta[k] for k in ("size", "sha256")}:
                raise ValueError(f"artifact mismatch for {key}")
        for directory in (target, target.parent):
            handle = os.open(directory, os.O_RDONLY | os.O_DIRECTORY)
            try:
                os.fsync(handle)
            finally:
                os.close(handle)
        entry["built_at"] = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())
        builds[tag] = entry
        with tempfile.NamedTemporaryFile(mode="w", dir=root, prefix=".manifest-", delete=False) as out:
            json.dump(data, out, indent=2, sort_keys=True)
            out.write("\n")
            os.fchmod(out.fileno(), 0o644)
            out.flush()
            os.fsync(out.fileno())
        try:
            os.replace(out.name, manifest)
            os.fsync(fd)
        finally:
            Path(out.name).unlink(missing_ok=True)
    finally:
        os.close(fd)
    print(f"Published {len(verified)} verified plugins to {target}")


if __name__ == "__main__":
    dest, src, tag, version, mode, *ids = sys.argv[1:]
    if mode not in {"all", "catalog"}:
        raise ValueError("unknown release mode")
    publish(Path(dest), Path(src), tag, version, ids, mode == "catalog")
