# Native verification

The browser tests open directly in PsiDE. These additional suites use a local Rust toolchain and the pinned platform Cargo workspace. Install Git, Python 3.12 or later, Rustup and the matching Psibase developer tools. Use local Git checkouts containing Psibase `dcea9c728f779e3fd1c2b515b4c639d3470f5dba` and PSIO `c9504032f069cdb49c6d6b7f6cf6a7add4a0413d`. When PSIO is checked out at `external/psio`, omit `--psio`.

**Native prerequisite** — Even with `--source`, the runner needs Psinet’s `tools/native-workspace.py` and `tools/app-deps.py`. For a standalone clone, pass `--psinet /path/to/psinet` unless Psibase is checked out at `psinet/psibase`. By default it reads the exact provider commits from the local Psinet mirrors. To supply the libraries yourself, use `--source DIR` with a directory of CID folders or a project containing `libraries/`. Pin verification runs in a temporary cache using `psidk` on PATH or `--psidk /path/to/psidk`.

From this repository's root, run the host tests with

```sh
rustup toolchain install 1.100.0 --profile minimal --target wasm32-wasip1
python3 native/test.py --psibase /path/to/psibase --psio /path/to/psio
```

The helper exports the pinned manifests, lock and support crates to scratch storage. It replaces each app source tree and integration test directory from this checkout. For Cargo it moves the two independent routing and envelope modules back to the service crate, preserving the original dependency graph. The host invocation includes the Python rejection checks and the Rust core, service, query, plugin, API and terminal tests.

For the contract integration suite, build a clean release in PsiDE or use the matching CLI. Pass the folder containing `server/favor.wasm` and `server/favor-query.wasm` to the test runner. The SDK package directory must include InviteService and the default package sets.

```sh
pside build . --out ../favor-release
PSIBASE_DATADIR=/path/to/share/psibase python3 native/test.py \
  --psibase /path/to/psibase --psio /path/to/psio --chain ../favor-release \
  --cargo-psibase /path/to/bin/cargo-psibase --psitest /path/to/bin/psitest-rs
```

Set `CARGO_TARGET_DIR` outside this repository to reuse compiled support crates. Once the dependencies are cached, set `CARGO_NET_OFFLINE=true` for local-only runs.

## Source provenance

The PsiDE service and the test reactor use the RustCrypto sources from the same Cargo lock. The project keeps chacha20 0.9.1, poly1305 0.8.0 and chacha20poly1305 0.10.1 with their manifests and MIT and Apache licenses. The in-memory compiler accepts Rust sources only. It uses the locked zeroize dependency directly with the upstream chacha20 zeroization feature enabled, omits a documentation-only README include and excludes non-Rust AVX2 fuzz data.

Run `python3 -I native/check-vendors.py` to compare all included files against checksum-verified crate archives in the Cargo cache. The deterministic two-hop fixture in `rust/favor-core/src/crypto.rs` also checks the encoded bytes against a digest recorded from the pinned native implementation.

The project includes the platform's unit generator and source snapshot, shared quiet-field helper and preference bootstrap. UI imports resolve locally or through the SDK. The browser-only QR encoder is an ES2022 module bundled from `qrcode/lib/browser.js` with esbuild 0.21.5. Package integrity values are recorded in [versions.json](../ui/vendor/versions.json). See [site dependencies](../site/DEPENDENCIES.txt) and [test licenses](../tests/vendor/LICENSES.txt).
