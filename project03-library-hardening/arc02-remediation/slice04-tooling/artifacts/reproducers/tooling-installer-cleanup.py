"""Run from a candidate checkout; all downloader/installer calls are inert."""
import os
import pathlib
import shutil
import subprocess
import tempfile

with tempfile.TemporaryDirectory() as work:
    root = pathlib.Path(work)
    shutil.copyfile("Makefile", root / "Makefile")
    stubs, temporary = root / "stubs", root / "owned-temp"
    stubs.mkdir()
    temporary.mkdir()
    log = root / "calls"
    scripts = {
        "curl": '#!/bin/sh\necho curl >> "$LOG"\necho partial\nexit "$CURL_RC"\n',
        "bash": '#!/bin/sh\necho bash >> "$LOG"\nexit "$INSTALL_RC"\n',
    }
    for name, text in scripts.items():
        path = stubs / name
        path.write_text(text)
        path.chmod(0o755)
    for shell in ("/bin/dash", "/bin/bash"):
        for download, install, installed, ok, calls in (
            (42, 0, False, False, ["curl"]),
            (0, 42, False, False, ["curl", "bash"]),
            (0, 0, False, True, ["curl", "bash"]),
            (42, 42, True, True, []),
        ):
            tool = stubs / "cargo-binstall"
            if installed:
                tool.write_text("#!/bin/sh\nexit 0\n")
                tool.chmod(0o755)
            elif tool.exists():
                tool.unlink()
            log.write_text("")
            result = subprocess.run(
                ["make", f"SHELL={shell}", "ensure-binstall"], cwd=root,
                text=True, capture_output=True,
                env={**os.environ, "PATH": f"{stubs}:/usr/bin:/bin", "TMPDIR": str(temporary),
                     "LOG": str(log), "CURL_RC": str(download), "INSTALL_RC": str(install)},
            )
            assert (result.returncode == 0) == ok, (shell, result)
            assert log.read_text().splitlines() == calls, (shell, result)
            assert not list(temporary.iterdir()), (shell, "owned temporary script leaked")
    print("8 inert installer failure, success, fast-path and cleanup cases passed")
