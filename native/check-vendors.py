"""Compare the browser build's RustCrypto sources to cached Cargo archives."""
from hashlib import sha256
from pathlib import Path
import os
import tarfile

ROOT = Path(__file__).resolve().parents[1] / "rust"
CACHE = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo")) / "registry/cache"
# From the pinned Psibase packages/user/Cargo.lock. No network requests.
PINS = {
    "chacha20-0.9.1": "c3613f74bd2eac03dad61bd53dbe620703d4371614fe0bc3b9f04dd36fe4e818",
    "chacha20poly1305-0.10.1": "10cd79432192d1c0f4e1a0fef9527696cc039165d729fb41b3f4f4f354c2dc35",
    "poly1305-0.8.0": "8159bd90725d2df49889a078b54f4f79e87f1f8a8444194cdca81d38f5393abf",
}


def check(package, digest):
    name = package.split("-")[0]
    root = ROOT / name
    matches = [p for p in CACHE.glob("*/" + package + ".crate") if sha256(p.read_bytes()).hexdigest() == digest]
    if not matches:
        raise SystemExit(f"Missing verified Cargo cache entry for {package}")
    expected = set()
    with tarfile.open(matches[0]) as archive:
        for entry in archive.getmembers():
            path = entry.name.removeprefix(package + "/")
            if path not in ("Cargo.toml.orig", "LICENSE-APACHE", "LICENSE-MIT", "README.md") and not (
                    path.startswith("src/") and path.endswith(".rs")):
                continue
            data = archive.extractfile(entry).read()
            if name == "chacha20" and path.endswith(".rs"):
                # The SDK names zeroize as a separate locked dependency.
                data = data.replace(b'#[cfg(feature = "zeroize")]\n', b"")
                data = data.replace(b"use cipher::zeroize::", b"use zeroize::")
            if name == "chacha20poly1305" and path == "src/lib.rs":
                # The SDK passes only Rust sources to the in-memory compiler.
                data = data.replace(b'#![doc = include_str!("../README.md")]\n', b"")
            expected.add(path)
            if (root / path).read_bytes() != data:
                raise SystemExit(f"Unexpected changes in {name}/{path}")
    files = {p.relative_to(root).as_posix() for p in root.rglob("*") if p.is_file()}
    if expected != files:
        raise SystemExit(f"Unexpected files in {name}: {files ^ expected}")
    print(f"{package} verified, {len(expected)} files")


for package, checksum in PINS.items():
    check(package, checksum)
