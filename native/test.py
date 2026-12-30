"""Run Favor host tests or load the exact PsiDE Wasm into disposable psitest chains."""
import argparse
import os
import runpy
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[1]
PSIBASE = "dcea9c728f779e3fd1c2b515b4c639d3470f5dba"
PSIO = "c9504032f069cdb49c6d6b7f6cf6a7add4a0413d"
RUST = "1.100.0"


def export(repo, revision, dest, *paths):
    dest.mkdir(parents=True, exist_ok=True)
    archive = dest.parent / (revision + ".tar")
    subprocess.run(["git", "--no-replace-objects", "-C", repo, "archive",
                    "-o", archive, revision, *paths], check=True)
    with tarfile.open(archive) as files:
        files.extractall(dest, filter="data")
    archive.unlink()


def replace(tree, target):
    # Never fill in a missing test or a deleted file from the SDK tree.
    if target.exists():
        shutil.rmtree(target)
    shutil.copytree(tree, target)


def stage(temp, platform, psio, inputs):
    root = temp / "platform"
    export(platform, PSIBASE, root, "packages", "rust", "external/psizam-artifact-codec",
           "apps", "APPS.toml")
    export(psio, PSIO, root / "external/psio", "rust")
    workspace = root / "packages/user"
    app = workspace / "Favor"
    for source, target in [
        ("favor-core", "core"),
        ("favor", "service"),
        ("r-favor", "query-service"),
        ("favor-client-api", "client-plugin/api"),
        ("favor-client-plugin", "client-plugin"),
        ("favor-cli-view", "cli-view"),
        ("profiles-client-api", "../Profiles/client-plugin/api"),
    ]:
        replace(inputs.crate(source) / "src", app / target / "src")
    inputs.link(workspace, {"Favor/service": ["tokens-service", "invite-service"]})
    for target in ["client-plugin", "cli-view"]:
        replace(ROOT / "native" / target / "tests", app / target / "tests")
    # Restore Cargo's original module boundary for its locked workspace.
    # PsiDE runs these service-independent modules in the same reactor as units.
    core = app / "core/src/lib.rs"
    core.write_text(core.read_text().replace("pub mod crypto;\n", "").replace("pub mod routing;\n", ""))
    for module in ("routing.rs", "crypto.rs"):
        (app / "core/src" / module).rename(app / "service/src" / module)
    lib = app / "service/src/lib.rs"
    lib.write_text(lib.read_text().replace("pub use favor_core::{crypto, routing};", "pub mod crypto;\npub mod routing;"))
    lib.write_text(lib.read_text().replace("../../favor-client-plugin/src/answers.rs",
                                           "../../client-plugin/src/answers.rs"))
    (app / "ui/dist").mkdir(exist_ok=True)
    (app / "client-plugin/dist").mkdir(exist_ok=True)
    return workspace


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--psibase", required=True, type=Path, help="Git checkout containing the pinned platform")
    parser.add_argument("--psio", type=Path, help="PSIO Git checkout, defaults to PSIBASE/external/psio")
    parser.add_argument("--chain", type=Path, help="Test the service Wasm from this PsiDE release folder")
    parser.add_argument("--cargo-psibase", default="cargo-psibase")
    parser.add_argument("--psitest", default="psitest-rs")
    parser.add_argument("--source", type=Path, help="Directory of provider CIDs or materialized library roots")
    parser.add_argument("--psidk", default="psidk", help="Path to the matching CID-aware SDK")
    parser.add_argument("--psinet", type=Path, help="Psinet checkout, defaults to PSIBASE/..")
    args = parser.parse_args()
    psinet = args.psinet or args.psibase.resolve().parent
    helper = psinet / "tools/native-workspace.py"
    if not helper.is_file():
        parser.error("Use --psinet to select the Psinet native test adapter")
    fixture = runpy.run_path(str(helper))["Fixture"]
    env = dict(os.environ, RUSTUP_TOOLCHAIN=RUST)
    with TemporaryDirectory(prefix="favor-native-") as tmp:
        scratch = Path(tmp)
        inputs = fixture(ROOT, scratch, args.psidk, args.source)
        target = Path(env.get("CARGO_TARGET_DIR", scratch / "target")).resolve()
        if target.is_relative_to(ROOT):
            parser.error("choose CARGO_TARGET_DIR outside the Favor project")
        if args.chain:
            cargo = shutil.which(args.cargo_psibase)
            tester = shutil.which(args.psitest)
            if not cargo or not tester:
                parser.error("use --cargo-psibase and --psitest to select the installed tools")
            if not env.get("PSIBASE_DATADIR"):
                parser.error("set PSIBASE_DATADIR to the SDK directory containing packages")
            for name, file in [("FAVOR_TEST_SERVICE", "favor.wasm"), ("FAVOR_TEST_QUERY_SERVICE", "favor-query.wasm")]:
                wasm = args.chain.resolve() / "server" / file
                if not wasm.is_file():
                    parser.error("missing PsiDE output " + str(wasm))
                env[name] = str(wasm)
            command = [Path(cargo).absolute(), "test", "--manifest-path", "Favor/service/Cargo.toml",
                       "--target-dir", target, "--psitest", Path(tester).absolute()]
        else:
            subprocess.run([sys.executable, "-B", "-m", "unittest", "test_rejections"], cwd=ROOT / "native", check=True)
            rustc = subprocess.check_output(["rustc", "-vV"], env=env, text=True)
            host = next(line.split()[1] for line in rustc.splitlines() if line.startswith("host: "))
            command = ["cargo", "test", "--release", "--locked", "--target", host, "--target-dir", target,
                       "-p", "favor-core", "-p", "favor", "-p", "r-favor", "-p", "favor-client-api",
                       "-p", "favor-client-plugin", "-p", "favor-cli-view"]
        workspace = stage(scratch, args.psibase, args.psio or args.psibase / "external/psio", inputs)
        subprocess.run(command, cwd=workspace, env=env, check=True)


if __name__ == "__main__":
    main()
