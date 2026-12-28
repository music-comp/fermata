"""Replay the Part I snapshot from its planning tree and shared Git objects."""
import csv
import hashlib
import json
import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BASE = "e3691438c4f7ce6eb7723d8d1a821e924f24d58a"


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT)


def check(test, message):
    if not test:
        raise ValueError(message)


def apply_delta(original, patch):
    """Apply the saved one-context unified hunks in memory without fuzz."""
    source = original.splitlines(True)
    result = []
    cursor = 0
    for line in patch.splitlines(True)[2:]:
        if line.startswith(b"@@ "):
            start = int(re.match(rb"@@ -(\d+)", line)[1]) - 1
            check(start >= cursor, line)
            result.extend(source[cursor:start])
            cursor = start
            continue
        check(line[:1] in (b" ", b"-", b"+"), line)
        if line[:1] != b"+":
            check(line[1:] == source[cursor], line)
            cursor += 1
        if line[:1] != b"-":
            result.append(line[1:])
    return b"".join(result + source[cursor:])


def recover(record, inputs):
    path = ROOT / record["planning_path"]
    check(path.is_file(), path)
    method, ref = record["disposition"], record["recovery"]
    if method == "verbatim":
        return path.read_bytes()
    if method in {"retired", "replaced", "historical", "reindexed"}:
        return git("cat-file", "blob", ref)
    if method == "retired-rule":
        return bytes.fromhex(ref)
    if method == "exact":
        return inputs[ref]
    if method == "body":
        key, start = ref.split("@")
        return inputs[key][int(start):]
    if method == "variant":
        key, delta = ref.split("+")
        return apply_delta(inputs[key], (ROOT / delta).read_bytes())
    check(method in {"embedded", "split"}, method)
    parts = []
    for span in ref.split(";"):
        filename, extent = span.split("@")
        start, size = map(int, extent.split("+"))
        parts.append((ROOT / filename).read_bytes()[start:start + size])
    return b"".join(parts)


def check_sources():
    with (ROOT / "artifacts/sources.tsv").open(encoding="utf-8") as stream:
        rows = list(csv.DictReader(stream, delimiter="\t"))
    names = git("ls-tree", "-r", "--name-only", BASE, "--", "crates/design",
                "workbench", "assets/analysis", "odm.toml", "CLAUDE.md")
    tracked = set(names.decode().splitlines())
    check(len(rows) == len({r["old_path"] for r in rows}) == 117, "inventory")
    check({r["old_path"] for r in rows if r["state"] == "tracked"} == tracked,
          "tracked path mismatch")
    inputs = {}
    for r in sorted(rows, key=lambda item: item["state"] != "tracked"):
        key, name = r["id"], r["old_path"]
        check(key not in inputs, key)
        data = recover(r, inputs)
        check(hashlib.sha256(data).hexdigest() == r["sha256"], name)
        if name in tracked:
            check(git("cat-file", "blob", BASE + ":" + name) == data, name)
        inputs[key] = data
    catalog = json.loads((ROOT / "artifacts/catalog-state.json").read_bytes())
    for i in range(1, 9):
        check(catalog["documents"][str(i)]["checksum"] ==
              hashlib.sha256(inputs[f"D{i:04}"]).hexdigest(), i)
    print(f"Reconstructed {len(inputs)} inputs including {len(tracked)} tracked files")
    return inputs


def check_layout(inputs):
    docs = [ROOT / "AGENTS.md", ROOT / "artifacts/migration.md"]
    total = 0
    for level, count in (("project", 2), ("arc", 6), ("slice", 32)):
        plans = list(ROOT.rglob(level + "-plan.md"))
        check(len(plans) == count, level)
        for plan in plans:
            parent = plan.parent
            check(re.fullmatch(level + r"\d{2}(-[a-z0-9]+)+", parent.name), parent)
            text = plan.read_text()
            if level == "project":
                check(text.startswith("---\nproject: " + parent.name + "\n"), plan)
                for field in ["status", "depends-on", "blocks", "related"]:
                    check("\n" + field + ": " in text.split("---")[1], field)
            if level != "slice":
                check("## Version History" in text, plan)
            else:
                check("Current assignment · none" in text, plan)
            ledger = parent / "ledger.md"
            docs.extend([plan, ledger])
            rows = re.findall(r"^\| ([PAS]\d{3}) \| (.*)$", ledger.read_text(), re.M)
            check(rows, ledger)
            for n, (key, detail) in enumerate(rows, 1):
                check(key == level[0].upper() + f"{n:03}", key)
                check(" | open | | " in detail, detail)
                for source, line in re.findall(r"([VD]\d{4}) L(\d+)", detail):
                    check(inputs[source].splitlines()[int(line)-1].strip(), detail)
            total += len(rows)
    check(len(list(ROOT.rglob("ledger.md"))) == 40, "ledger count")
    check(len(list(ROOT.rglob("cc-prompt*.md"))) == 5, "prompt count")
    check(not list(ROOT.rglob("*verification.md")) and
          not list(ROOT.rglob("closing-report.md")), "unexpected closure")
    links = 0
    for path in docs:
        new_text = path.read_text().split("**Historical source**")[0]
        for target in re.findall(r"\]\(([^)]+)\)", new_text):
            check((path.parent / target).is_file(), (path, target))
            links += 1
    print(f"40 plans and ledgers, {total} open rows, {links} local links")


if __name__ == "__main__":
    check_layout(check_sources())
