"""Run from the candidate checkout: inert failed download must fail make."""
import os
import pathlib
import subprocess
import tempfile
with tempfile.TemporaryDirectory() as work:
    root = pathlib.Path(work)
    (root / "Makefile").write_text(pathlib.Path("Makefile").read_text())
    stubs = root / "stubs"
    stubs.mkdir()
    for name, script in [("curl", "#!/bin/sh\nexit 42\n"), ("bash", "#!/bin/sh\ncat >/dev/null\nexit 0\n")]:
        path = stubs / name
        path.write_text(script)
        path.chmod(0o755)
    result = subprocess.run(["make", "ensure-binstall"], cwd=root, text=True, capture_output=True,
                            env={**os.environ, "PATH": str(stubs) + ":/usr/bin:/bin"})
    assert result.returncode != 0, (result.returncode, result.stdout, result.stderr)
    print("Inert failed-download prerequisite correctly rejected")
