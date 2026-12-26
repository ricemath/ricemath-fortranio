"""Checks that CHANGELOG.md, CITATION.cff, .zenodo.json and NOTICE agree with the version in Cargo.toml."""
import json
import os
import re
import sys

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")


def read(name):
    with open(os.path.join(ROOT, name), encoding="utf-8") as handle:
        return handle.read()


def zenodo_notice_errors(version, name):
    errors = []
    zen = json.loads(read(".zenodo.json"))
    if zen.get("version") != version:
        errors.append(f".zenodo.json version is not {version}")
    if zen.get("title") != name:
        errors.append(f".zenodo.json title is not {name}")
    if not read("NOTICE").startswith(name):
        errors.append(f"NOTICE does not start with {name}")
    if "version" in read("NOTICE").lower() and version not in read("NOTICE"):
        errors.append(f"NOTICE names another version than {version}")
    return errors


def main():
    errors = []
    cargo = read("Cargo.toml")
    found = [re.search(r"^" + k + r'\s*=\s*"([^"]+)"', cargo, re.MULTILINE) for k in ("version", "name")]
    if not all(found):
        sys.exit("release files: Cargo.toml has no name or version")
    version, name = (m.group(1) for m in found if m)
    if not re.search(r"^## " + re.escape(version) + r"\b", read("CHANGELOG.md"), re.MULTILINE):
        errors.append(f"CHANGELOG.md has no section '## {version}'")
    cff = re.search(r'^version:\s*"?([^"\n]+)"?', read("CITATION.cff"), re.MULTILINE)
    if not cff or cff.group(1).strip() != version:
        errors.append(f"CITATION.cff version is not {version}")
    if f'title: "{name}"' not in read("CITATION.cff"):
        errors.append(f"CITATION.cff title is not {name}")
    errors += zenodo_notice_errors(version, name)
    if not re.search(r"^publish\s*=\s*false", cargo, re.MULTILINE):
        errors.append("Cargo.toml: publish = false was removed; the owner does that at release")
    if errors:
        sys.exit("release files: " + "; ".join(errors))
    print(f"release files: agree with version {version}")


main()
