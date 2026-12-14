#!/usr/bin/env python3
"""Basic consistency check for the initial text-only import, not a runtime test."""
import json, re
from pathlib import Path
root = Path(__file__).resolve().parents[1]
def read(p): return (root/p).read_text(encoding="utf-8")
def obj(p): return json.loads(read(p))
doc = read("HumanOS_Design_v3.2.md")
base = read("docs/design-baseline.md")
assert doc.split("\n---\n# 20 | Machine-readable architecture atlas", 1)[0].rstrip() == base.rstrip()
index = obj("specification/architecture-index.json")
ids = set()
for name, count in index["counts"].items():
    records = obj("specification/"+name+".json")["records"]
    assert len(records) == count, name
    for r in records:
        assert r["id"] not in ids, r["id"]
        ids.add(r["id"])
        assert r["id"] in base
assert len(index["diagrams"]) == 18
for d in index["diagrams"]:
    ids.add(d["id"])
    assert read(d["source"]).strip() in doc
    assert all(ref in ids for ref in d["refs"])
t = obj("specification/traceability.json")
assert {n["id"] for n in t["nodes"]} == ids
assert all(l["source"] in ids and l["target"] in ids for l in t["links"])
graphs = obj("specification/graphs.json")["graphs"]
assert len(graphs) == 18
for g in graphs:
    nodes = {n["id"] for n in g["nodes"]}
    assert len(nodes) == len(g["nodes"])
    assert all(e["source"] in nodes and e["target"] in nodes for e in g["edges"])
print("PASS: text snapshot IDs, references, graph endpoints, baseline and embedded Mermaid. No runtime tests executed.")
