"""Inspect the 0.3.0 package against the checkout and Git HEAD."""
import hashlib,json,subprocess,tarfile
from pathlib import Path
import tomllib
version="0.3.0"
name="fermata-"+version
package=Path("target/package")/(name+".crate")
sha=subprocess.check_output(["git","rev-parse","HEAD"],text=True).strip()
with tarfile.open(package) as tar:
    prefix=name+"/"
    paths={m.name[len(prefix):] for m in tar if m.name.startswith(prefix)}
    def data(path):
        return tar.extractfile(prefix+path).read()
    assert all(m.isfile() and m.name.startswith(prefix) and ".." not in Path(m.name).parts for m in tar)
    assert not any("project03" in p or ".worktrees" in p for p in paths)
    vcs=json.loads(data(".cargo_vcs_info.json"))
    assert vcs["git"]["sha1"]==sha and not vcs["git"].get("dirty")
    assert vcs["path_in_vcs"]=="crates/fermata"
    manifest=tomllib.loads(data("Cargo.toml").decode())["package"]
    assert manifest["name"]=="fermata" and manifest["version"]==version
    assert manifest["license"]=="MIT OR Apache-2.0"
    assert data("README.md")==Path("README.md").read_bytes()
    base=Path("crates/fermata")
    for p in ["LICENSE-APACHE","LICENSE-MIT","assets/repl/banner.txt","src/import.rs","src/fidelity_tests.rs","tests/cli_import.rs","tests/cli_output.rs","tests/conversion_bounds.rs"]:
        assert data(p)==(base/p).read_bytes(),p
    assert data("Cargo.toml.orig")== (base/"Cargo.toml").read_bytes()
    for p in base.rglob("*.rs"):
        if p.relative_to(base).parts[0] in ("src","tests"):
            assert data(str(p.relative_to(base)))==p.read_bytes(),p
    print("SHA",sha,"files",len(paths),"crate bytes",package.stat().st_size,"sha256",hashlib.sha256(package.read_bytes()).hexdigest())
    print("Package has original manifest, matching licenses, README, Rust source, tests and banner.")
