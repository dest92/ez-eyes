"""Repository checks shared by local recipes and CI (Python 3, stdlib only)."""

import argparse
import json
import re
import subprocess
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
MAX_LINES = 300
ALLOWED = {
    "ezeyes-core": set(),
    "ezeyes-platform": {"ezeyes-core"},
    "ezeyes": {"ezeyes-core", "ezeyes-platform"},
}


def command(*args):
    return subprocess.check_output(args, cwd=ROOT)


def repo_files():
    listed = command("git", "ls-files", "--cached", "--others", "--exclude-standard", "-z")
    paths = []
    for entry in sorted({entry for entry in listed.split(b"\0") if entry}):
        path = ROOT / entry.decode("utf-8")
        if path.is_file():
            paths.append(path)
    return paths


def file_size():
    violations = []
    for path in repo_files():
        if path.suffix != ".rs":
            continue
        with path.open(encoding="utf-8") as source:
            lines = sum(1 for _ in source)
        if lines > MAX_LINES:
            violations.append(
                f"{path.relative_to(ROOT)}: {lines} lines; split by responsibility (max {MAX_LINES})."
            )
    return violations


def line_endings():
    """Eval q0005: reject CRLF line endings in text files."""
    violations = []
    for path in repo_files():
        data = path.read_bytes()
        if b"\0" in data:
            continue
        if b"\r\n" in data:
            violations.append(
                f"{path.relative_to(ROOT)}: CRLF line endings; convert to LF (see .editorconfig and .gitattributes)."
            )
    return violations


def spec_names():
    """Eval q0006: enforce lowercase spec filenames and forbid case-insensitive collisions."""
    specs_dir = ROOT / "docs" / "specs"
    pattern = re.compile(r"^f[0-9]{3}-[a-z0-9-]+\.md$")
    seen = {}
    violations = []
    for path in repo_files():
        if path.parent != specs_dir:
            continue
        name = path.name
        folded = name.casefold()
        if folded in seen:
            violations.append(
                f"{path.relative_to(ROOT)}: case-insensitive collision with {seen[folded]}."
            )
        else:
            seen[folded] = name
        if name == "TEMPLATE.md":
            continue
        if not pattern.fullmatch(name):
            violations.append(
                f"{path.relative_to(ROOT)}: invalid spec name; expected lowercase fNNN-slug.md (or TEMPLATE.md)."
            )
    return violations


def just_recipes():
    """Eval q0001: every 'just <recipe>' in AGENTS.md exists in justfile and check-all runs deterministic."""
    agents = (ROOT / "AGENTS.md").read_text(encoding="utf-8")
    justfile = (ROOT / "justfile").read_text(encoding="utf-8")
    mentioned = sorted(set(re.findall(r"`just\s+([a-z][a-z0-9-]*)`", agents)))
    defined = set(re.findall(r"^([a-z][a-z0-9-]*)\s*:", justfile, re.MULTILINE))
    defined |= set(re.findall(r"^alias\s+([a-z][a-z0-9-]*)\s*:=", justfile, re.MULTILINE))
    violations = [
        f"AGENTS.md references 'just {recipe}', which is missing from justfile."
        for recipe in mentioned
        if recipe not in defined
    ]
    match = re.search(r"^check-all\s*:(.*)$", justfile, re.MULTILINE)
    deps = match.group(1).split() if match else []
    if "deterministic" not in deps:
        violations.append("justfile: 'check-all' must depend on 'deterministic'.")
    return violations


def architecture():
    metadata = json.loads(
        command("cargo", "metadata", "--locked", "--no-deps", "--format-version", "1")
    )
    members = set(metadata["workspace_members"])
    packages = [package for package in metadata["packages"] if package["id"] in members]
    violations = []
    names = {package["name"] for package in packages}
    if names != ALLOWED.keys():
        violations.append("Workspace boundaries changed; record an ADR and update ALLOWED in scripts/check.py.")
    for package in packages:
        name = package["name"]
        allowed = ALLOWED.get(name, set())
        for dependency in package["dependencies"]:
            target = dependency["name"]
            if target in names and target not in allowed:
                violations.append(f"{name} -> {target}: forbidden dependency; see docs/architecture.md.")
    return violations


def toolchain():
    """Eval q0040: pin the exact Rust toolchain so local and CI lints never drift."""
    text = (ROOT / "rust-toolchain.toml").read_text(encoding="utf-8")
    match = re.search(r'^channel\s*=\s*"([^"]*)"', text, re.MULTILINE)
    if match and re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", match.group(1)):
        return []
    return ["rust-toolchain.toml: channel must be an exact version such as \"1.100.1\", not a moving channel."]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    checks = {
        "file-size": file_size,
        "architecture": architecture,
        "just-recipes": just_recipes,
        "line-endings": line_endings,
        "spec-names": spec_names,
        "toolchain": toolchain,
    }
    parser.add_argument("check", choices=checks)
    args = parser.parse_args()
    violations = checks[args.check]()
    if violations:
        print("\n".join(violations))
        return 1
    print(f"{args.check}: OK")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
