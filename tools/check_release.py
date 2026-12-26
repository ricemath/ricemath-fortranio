#!/usr/bin/env python3
"""Checks that CHANGELOG.md, CITATION.cff, .zenodo.json and NOTICE agree with the version in Cargo.toml."""
import json
import os
import re
import sys

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")


def read(name):
    with open(os.path.join(ROOT, name), encoding="utf-8") as handle:
        return handle.read()


def main():
    errors = []
    cargo = read("Cargo.toml")
    version = re.search(r'^version\s*=\s*"([^"]+)"', cargo, re.M).group(1)
    name = re.search(r'^name\s*=\s*"([^"]+)"', cargo, re.M).group(1)
    if not re.search(r"^## " + re.escape(version) + r"\b", read("CHANGELOG.md"), re.M):
        errors.append(f"CHANGELOG.md has no section '## {version}'")
    cff = re.search(r'^version:\s*"?([^"\n]+)"?', read("CITATION.cff"), re.M)
    if not cff or cff.group(1).strip() != version:
        errors.append(f"CITATION.cff version is not {version}")
    if f'title: "{name}"' not in read("CITATION.cff"):
        errors.append(f"CITATION.cff title is not {name}")
    zen = json.loads(read(".zenodo.json"))
    if zen.get("version") != version:
        errors.append(f".zenodo.json version is not {version}")
    if zen.get("title") != name:
        errors.append(f".zenodo.json title is not {name}")
    if not read("NOTICE").startswith(name):
        errors.append(f"NOTICE does not start with {name}")
    if "version" in read("NOTICE").lower() and version not in read("NOTICE"):
        errors.append(f"NOTICE names another version than {version}")
    if not re.search(r"^publish\s*=\s*false", cargo, re.M):
        errors.append("Cargo.toml: publish = false was removed; the owner does that at release")
    if errors:
        sys.exit("release files: " + "; ".join(errors))
    print(f"release files: agree with version {version}")


main()
