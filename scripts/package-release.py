#!/usr/bin/env python3
"""Build the public ZIP and loose GitHub assets from a tested catalog-only distribution.

Run with Python 3.11+ and a fresh output path. The release must be built with
PERMS_EDITOR_URL= so that independent servers are not tied to a hosted editor.
"""
import argparse
import hashlib
import json
from pathlib import Path
import re
import tempfile
import tomllib
from zipfile import ZipFile, ZIP_DEFLATED, ZipInfo

ROOT = Path(__file__).resolve().parents[1]


def catalog():
    script = (ROOT / "scripts" / "publish.sh").read_text()
    rows = re.findall(r'^  "([a-z0-9_]+)\|[^"|]+\|([^"|]+)\|[^"]+"$', script, re.M)
    permissions = {key: value.split() for key, value in rows if key != "voice"}
    if not permissions or len(permissions) != len(rows) - 1:
        raise ValueError("unexpected catalog in publish.sh")
    return permissions


def checksums(items):
    lines = [f"{hashlib.sha256(data).hexdigest()}  {name}\n" for name, data in sorted(items.items())]
    return "".join(lines).encode()


def package(dist, output):
    cfg = tomllib.loads((ROOT / "Cargo.toml").read_text())["workspace"]
    tag = cfg["dependencies"]["pumpkin-plugin-api"]["tag"]
    version = cfg["package"]["version"]
    if not re.fullmatch(r"\d+\.\d+\.\d+", version):
        raise ValueError("expected a release version")
    permissions = catalog()
    build = json.loads((dist / "manifest.json").read_bytes())["builds"][tag]
    expected = {p: f"{p}.wasm" for p in permissions} | {"pregen": "libpregen.so"}
    if set(build) != set(expected) | {"built_at"}:
        raise ValueError("expected a fresh catalog-only distribution")
    files = {}
    for plugin, name in expected.items():
        info = build[plugin]
        path = (dist / info["file"]).resolve()
        if not path.is_relative_to(dist.resolve()) or path.name != name or info["version"] != version:
            raise ValueError(f"invalid file or version for {plugin}")
        data = path.read_bytes()
        if len(data) != info["size"] or hashlib.sha256(data).hexdigest() != info["sha256"]:
            raise ValueError(f"hash or length mismatch for {plugin}")
        if not data.startswith(b"\x7fELF" if plugin == "pregen" else b"\0asm"):
            raise ValueError(f"unexpected file format for {plugin}")
        if b"perms.mcsv.me" in data:
            raise ValueError("build with PERMS_EDITOR_URL= for a public release")
        files[name] = data

    lines = [f"# Pumpkin {tag} / plugins {version}", "# Copy only entries for plugins you install.", ""]
    for plugin, grants in sorted(permissions.items()):
        lines.extend([f"[plugins.overrides.{plugin}]", "allowed_permissions = " + json.dumps(grants), ""])
    example = "\n".join(lines).encode()
    parsed = tomllib.loads(example.decode())["plugins"]["overrides"]
    if {k: v["allowed_permissions"] for k, v in parsed.items()} != permissions:
        raise ValueError("sandbox permission example is incomplete")

    bundle = {f"plugins/{k}": v for k, v in files.items()}
    bundle["LICENSE"] = (ROOT / "LICENSE").read_bytes()
    bundle["pumpkin.toml.example"] = example
    bundle["SHA256SUMS"] = checksums(bundle)
    base = f"pumpkin-plugins-{version}"
    if output.exists():
        raise FileExistsError(output)
    with tempfile.TemporaryDirectory(dir=output.parent) as tmp:
        tmp = Path(tmp)
        archive = tmp / f"{base}.zip"
        with ZipFile(archive, "x") as z:
            for name, data in sorted(bundle.items()):
                info = ZipInfo(f"{base}/{name}")
                info.create_system = 3
                info.external_attr = 0o100644 << 16
                z.writestr(info, data, compress_type=ZIP_DEFLATED, compresslevel=9)
        with ZipFile(archive) as z:
            if len(z.infolist()) != len(bundle) or any(z.read(f"{base}/{k}") != v for k, v in bundle.items()):
                raise ValueError("zip verification failed")
        for name, data in files.items():
            (tmp / name).write_bytes(data)
        (tmp / "SHA256SUMS").write_bytes(checksums(files | {archive.name: archive.read_bytes()}))
        output.mkdir()
        for item in tmp.iterdir():
            item.rename(output / item.name)
    print(f"{version} for {tag}, {len(files)} plugins, ZIP and SHA256SUMS in {output}")


if __name__ == "__main__":
    args = argparse.ArgumentParser(description=__doc__)
    args.add_argument("dist", type=Path)
    args.add_argument("output", type=Path)
    options = args.parse_args()
    package(options.dist, options.output)
