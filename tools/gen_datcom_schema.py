"""Make src/datcom/schema.rs from docs/sources/datcom/namelist.pdf (needs pdftotext).

Usage: python3 -I tools/gen_datcom_schema.py > src/datcom/schema.rs
"""
import hashlib
import re
import subprocess

PDF = "docs/sources/datcom/namelist.pdf"
SHA256 = "66a8c356eabe238d3ec8a626044df3072302b0facc037804178eb549622a9ad6"
with open(PDF, "rb") as f:
    if hashlib.sha256(f.read()).hexdigest() != SHA256:
        raise SystemExit("namelist.pdf does not match the SHA-256 in PROVENANCE.d/last-points.md")
text = subprocess.run(["pdftotext", "-layout", "docs/sources/datcom/namelist.pdf", "-"],
                      capture_output=True, text=True, check=True).stdout
groups = {}
order = []
cur = None
for line in text.splitlines():
    m = re.match(r"^\s*NAMELIST\s+([A-Z0-9]+)\s*$", line)
    if m:
        cur = m.group(1)
        if cur not in groups:
            groups[cur] = {}
            order.append(cur)
        continue
    if cur is None:
        continue
    m = re.match(r"^\s{0,3}([A-Z][A-Z0-9]*)\s+(?:/\s+)?(-|\d+)?(?:\s|$)", line)
    if m and not line.startswith("  Variable") and m.group(1) not in ("DIGITAL", "Name", "Variable"):
        name, dim = m.group(1), m.group(2)
        if name in ("NAMELIST", "NOT", "DEFINED"):
            continue
        n = int(dim) if dim and dim != "-" else 1
        if name not in groups[cur] or n > groups[cur][name]:
            groups[cur][name] = n
print("//! The names of the DATCOM namelists with their array limits. Made by `tools/gen_datcom_schema.py` from")
print("//! docs/sources/datcom/namelist.pdf; do not edit by hand.")
print()
print("/// The groups: name, then (variable, number of elements) pairs; 1 is a scalar.")
print("pub(crate) const GROUPS: &[(&str, &[(&str, usize)])] = &[")
for g in order:
    items = ", ".join(f'("{k}", {v})' for k, v in groups[g].items())
    print(f'    ("{g}", &[{items}]),')
print("];")
