"""Smoke-test Swagger UI assets from a relocated debug executable."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

repo = Path(__file__).resolve().parents[2]
name = "native_swagger_setup"
test = "setup_serves_raw_documents_without_disabling_application_interceptors"

with tempfile.TemporaryDirectory(prefix="nestrs-swagger-relocation-") as scratch:
    scratch = Path(scratch)
    build = scratch / "build"
    runtime = scratch / "runtime"
    runtime.mkdir()
    env = os.environ.copy()
    env["CARGO_TARGET_DIR"] = str(build)
    output = subprocess.check_output(
        ["cargo", "test", "--locked", "--test", name, "--no-run", "--message-format=json"],
        cwd=repo,
        env=env,
        text=True,
    )
    executable = next(
        Path(event["executable"])
        for event in map(json.loads, output.splitlines())
        if event.get("reason") == "compiler-artifact"
        and event.get("executable")
        and event["target"]["name"] == name
    )
    relocated = runtime / executable.name
    shutil.copy2(executable, relocated)
    # Outside the working directory alone is insufficient: rust-embed's debug
    # fallback uses the absolute build path that was compiled into the binary.
    build.rename(scratch / "removed-build")
    listed = subprocess.check_output([str(relocated), "--list"], cwd=runtime, text=True)
    if f"{test}: test" not in listed.splitlines():
        raise RuntimeError(f"missing native HTTP smoke test: {test}")
    subprocess.run([str(relocated), "--exact", test], cwd=runtime, check=True)
