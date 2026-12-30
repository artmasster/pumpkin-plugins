"""Exercise publishing and packaging with synthetic files and a private temporary directory."""
from contextlib import redirect_stdout
import io
import json
from pathlib import Path
import runpy
import tempfile
import tomllib
import unittest
from unittest.mock import patch
from zipfile import ZipFile

HERE = Path(__file__).resolve().parent
stage = runpy.run_path(str(HERE / "stage-build.py"))
release = runpy.run_path(str(HERE / "package-release.py"))
cfg = tomllib.loads((HERE.parent / "Cargo.toml").read_text())["workspace"]
TAG = cfg["dependencies"]["pumpkin-plugin-api"]["tag"]
VERSION = cfg["package"]["version"]


class ReleaseTest(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.dest = Path(temp.name) / "dist"
        self.output = self.dest.parent / "public"
        self.src = self.dest.parent / "src"
        self.src.mkdir()
        self.ids = list(release["catalog"]())
        for key in self.ids + ["voice"]:
            (self.src / (key + ".wasm")).write_bytes(b"\0asm" + key.encode())
        (self.src / "libpregen.so").write_bytes(b"\x7fELFtest")
        self.manifest = self.dest / "manifest.json"

    def publish(self, catalog=True, version=VERSION, tag=TAG):
        ids = self.ids if catalog else [*self.ids, "voice"]
        with redirect_stdout(io.StringIO()):
            stage["publish"](self.dest, self.src, tag, version, ids, catalog)
        return json.loads(self.manifest.read_bytes())["builds"]

    def test_catalog_preserves_other_builds_and_previous_files(self):
        other = "0.1.0+1.2-3.4"
        self.publish(tag=other)
        old = self.publish(catalog=False, version="0.0.1")
        (self.src / "basics.wasm").write_bytes(b"\0asmchanged")
        new = self.publish()
        self.assertEqual(new[other], old[other])
        self.assertEqual(new[TAG]["voice"], old[TAG]["voice"])
        self.assertNotEqual(new[TAG]["basics"]["file"], old[TAG]["basics"]["file"])
        for key, meta in old[TAG].items():
            if key != "built_at":
                self.assertEqual(stage["details"](self.dest / meta["file"])["sha256"], meta["sha256"])
        with self.assertRaises(ValueError):
            release["package"](self.dest, self.output)

    def test_failed_switch_keeps_old_manifest_and_retry_is_safe(self):
        self.publish()
        before = self.manifest.read_bytes()
        (self.src / "basics.wasm").write_bytes(b"\0asmnew")
        with patch("os.replace", side_effect=OSError("interruption")), self.assertRaises(OSError):
            self.publish()
        self.assertEqual(before, self.manifest.read_bytes())
        self.assertFalse(list(self.dest.glob(".manifest-*")))
        self.publish()
        self.assertNotEqual(before, self.manifest.read_bytes())

    def test_public_bundle_matches_catalog_and_sandbox_permissions(self):
        self.publish()
        with redirect_stdout(io.StringIO()):
            release["package"](self.dest, self.output)
        base = f"pumpkin-plugins-{VERSION}"
        with ZipFile(self.output / f"{base}.zip") as zipped:
            self.assertIsNone(zipped.testzip())
            self.assertEqual(set(zipped.namelist()), {
                *(f"{base}/plugins/{p}.wasm" for p in self.ids),
                f"{base}/plugins/libpregen.so", f"{base}/LICENSE",
                f"{base}/pumpkin.toml.example", f"{base}/SHA256SUMS",
            })
            parsed = tomllib.loads(zipped.read(f"{base}/pumpkin.toml.example").decode())
            overrides = parsed["plugins"]["overrides"]
            self.assertEqual(set(overrides), set(self.ids))
            self.assertEqual({p: v["allowed_permissions"] for p, v in overrides.items()}, release["catalog"]())
            self.assertEqual({p for p, v in overrides.items() if "network.tcp.bind" in v["allowed_permissions"]},
                             {"worldmap", "customitems", "models", "voting"})
            for p in ("playerwarps", "trade", "vaults", "redeem", "reports", "menus"):
                self.assertEqual(overrides[p]["allowed_permissions"], ["fs.read.data", "fs.write.data"])
        raw = {p.name: p.read_bytes() for p in self.output.iterdir() if p.name != "SHA256SUMS"}
        self.assertEqual(release["checksums"](raw), (self.output / "SHA256SUMS").read_bytes())
        self.assertNotIn("voice.wasm", raw)

    def test_incomplete_or_wrong_build_cannot_be_packaged(self):
        info = self.publish()[TAG]
        (self.dest / info["perms"]["file"]).write_bytes(b"\0asmchanged")
        with self.assertRaises(ValueError):
            release["package"](self.dest, self.output)
        (self.src / "perms.wasm").write_bytes(b"\0asmperms.mcsv.me")
        self.publish()
        with self.assertRaises(ValueError):
            release["package"](self.dest, self.output)
        self.assertFalse(self.output.exists())


if __name__ == "__main__":
    unittest.main()
