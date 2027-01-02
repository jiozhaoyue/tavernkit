#!/usr/bin/env python3
"""Validate a DAG dataset JSON document against dataset.schema.json."""

from __future__ import annotations

import json
import sys
from pathlib import Path

from jsonschema import Draft202012Validator


def validate_dataset(dataset_path: Path, schema_path: Path) -> list[str]:
    schema = json.loads(schema_path.read_text(encoding="utf-8"))
    data = json.loads(dataset_path.read_text(encoding="utf-8"))
    validator = Draft202012Validator(schema)
    errors = [
        f"schema:{'/'.join(str(p) for p in err.path) or '<root>'}: {err.message}"
        for err in sorted(validator.iter_errors(data), key=lambda e: list(e.path))
    ]
    if errors:
        return errors

    tree_ids = {t["id"] for t in data["trees"]}
    node_ids = set()
    for node in data["nodes"]:
        nid = node["id"]
        if nid in node_ids:
            errors.append(f"ref:nodes: duplicate node id {nid!r}")
        node_ids.add(nid)
        if node["treeId"] not in tree_ids:
            errors.append(f"ref:nodes/{nid}/treeId: unknown tree {node['treeId']!r}")

    for tree in data["trees"]:
        if tree["rootNodeId"] not in node_ids:
            errors.append(
                f"ref:trees/{tree['id']}/rootNodeId: unknown node {tree['rootNodeId']!r}"
            )

    edge_ids = set()
    for edge in data["edges"]:
        eid = edge["id"]
        if eid in edge_ids:
            errors.append(f"ref:edges: duplicate edge id {eid!r}")
        edge_ids.add(eid)
        if edge["source"] not in node_ids:
            errors.append(f"ref:edges/{eid}/source: unknown node {edge['source']!r}")
        if edge["target"] not in node_ids:
            errors.append(f"ref:edges/{eid}/target: unknown node {edge['target']!r}")

    return errors


def main(argv: list[str]) -> int:
    if len(argv) < 2 or len(argv) > 3:
        print(f"Usage: {argv[0]} <dataset.json> [schema.json]", file=sys.stderr)
        return 2
    dataset_path = Path(argv[1]).resolve()
    schema_path = (
        Path(argv[2]).resolve()
        if len(argv) == 3
        else Path(__file__).resolve().with_name("dataset.schema.json")
    )
    errors = validate_dataset(dataset_path, schema_path)
    if errors:
        for msg in errors:
            print(msg, file=sys.stderr)
        return 1
    print(f"OK: {dataset_path.name} matches {schema_path.name}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
