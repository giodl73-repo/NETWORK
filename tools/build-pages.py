"""Build PYLON's historical source inspector and synthetic capacity sandbox from its native Rust core."""
import argparse
import hashlib
import json
import shutil
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def run(*args):
    subprocess.run(args, cwd=ROOT, check=True)



def canonical_blob(path):
    blob = subprocess.check_output(["git", "show", "HEAD:" + path], cwd=ROOT)
    working = (ROOT / path).read_bytes()
    if not path.endswith((".pdf", ".part01", ".part02")):
        working = working.replace(b"\r\n", b"\n")
    if working != blob:
        raise ValueError("Uncommitted source input differs from Git bytes: " + path)
    return blob


def source_evidence(output):
    paths = ["data/source-evidence/bpa-pdci-2014/bpa-pdci-fonsi-2014.pdf", "data/bpa-historical-transfer.v1.json", "data/source-evidence/bpa-pdci-2014/retrieval.json", "data/browser-reference.v1.json"]
    storage_path = "data/source-evidence/bpa-pdci-2014/storage.json"
    storage = json.loads(canonical_blob(storage_path))
    chunks = []
    for part in storage["parts"]:
        chunk = canonical_blob(part["repository_path"])
        assert len(chunk) == part["bytes"] and hashlib.sha256(chunk).hexdigest() == part["sha256"]
        chunks.append(chunk)
    pdf = b"".join(chunks)
    assert len(storage["parts"]) == 2 and len(pdf) == storage["bytes"] and hashlib.sha256(pdf).hexdigest() == storage["sha256"]
    blobs = [pdf, *map(canonical_blob, paths[1:])]
    pdf, fixture_bytes, capture_bytes, reference_bytes = blobs
    fixture, capture, reference = map(json.loads, blobs[1:])
    assert pdf.startswith(b"%PDF-")
    assert hashlib.sha256(pdf).hexdigest() == capture["sha256"] == fixture["pdf_sha256"]
    assert len(pdf) == capture["bytes"] == fixture["pdf_bytes"] == 520555
    assert fixture["before_mw"] == reference["pre_upgrade_mw"] == 3100
    assert fixture["proposed_mw"] == reference["planned_upgrade_mw"] == 3220
    assert fixture["document_vintage"] == capture["document_vintage"] == "2014-08"
    assert fixture["source_id"] == capture["source_id"]
    assert fixture["source_url"] == capture["resolved_url"] == capture["requested_url"]
    assert fixture["retrieved_at_utc"] == capture["retrieved_at_utc"]
    assert capture["document_pages"] == fixture["document_pages"] == 20
    assert not any(capture[k] for k in ["publication_date_from_last_modified", "completion_verified", "current_operating_limit_verified"])
    references = []
    for view in ["summary", "before", "proposal", "change"]:
        query = ROOT / f"fixtures/source-{view}.json"
        canonical = subprocess.check_output(["cargo", "run", "--quiet", "--locked", "-p", "pylon-web", "--example", "source_reference", "--", str(query)], cwd=ROOT, text=True, encoding="utf-8").strip()
        assert json.loads(canonical)["source"] == fixture
        references.append({"input": query.read_text(encoding="utf-8").strip(), "canonical": canonical})
    legacy = [json.loads(line) for line in subprocess.check_output(["cargo", "run", "--quiet", "--locked", "-p", "pylon-web", "--example", "legacy_reference"], cwd=ROOT, text=True, encoding="utf-8").splitlines()]
    assert legacy == json.loads((ROOT / "fixtures/pre-source-legacy.json").read_text(encoding="utf-8"))["queries"]
    (ROOT / ".cache").mkdir(exist_ok=True)
    (ROOT / ".cache/source-references.json").write_text(json.dumps({"queries": references, "legacy": legacy}, indent=2), encoding="utf-8")
    (output / "sources").mkdir(exist_ok=True)
    destinations = ["sources/bpa-pdci-fonsi-2014.pdf", "sources/historical-transfer.json", "sources/retrieval.json", "reference.json"]
    custody = []
    for path, blob, dest in zip(paths, blobs, destinations, strict=True):
        (output / dest).write_bytes(blob)
        item = {"repository_path": path, "path": dest, "bytes": len(blob), "sha256": hashlib.sha256(blob).hexdigest(), "byte_scope": "unchanged publisher PDF assembled from committed byte ranges" if path.endswith(".pdf") else "committed LF repository metadata"}
        if path.endswith(".pdf"):
            item.update({"storage_manifest": storage_path, "assembled_from": storage["parts"]})
        custody.append(item)
    (output / "source-custody.json").write_text(json.dumps({"artifacts": custody, "old_reference_capture_reverified": False, "current_operating_limit_verified": False}, indent=2), encoding="utf-8")
    (output / "source-note.md").write_bytes(canonical_blob("docs/historical-source-note.md"))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, default=Path("dist/PYLON"))
    args = parser.parse_args()
    output = args.output.resolve()
    if output == ROOT / "dist" or ROOT / "dist" not in output.parents:
        raise ValueError("Output must be a directory inside dist")
    version = subprocess.check_output(["wasm-bindgen", "--version"], text=True).strip()
    if version != "wasm-bindgen 0.2.127":
        raise ValueError(f"Expected wasm-bindgen 0.2.127, found {version}")
    run("cargo", "build", "--locked", "--release", "--target", "wasm32-unknown-unknown", "-p", "pylon-web", "--lib", "--features", "wasm")
    metadata = json.loads(subprocess.check_output(["cargo", "metadata", "--no-deps", "--format-version", "1"], cwd=ROOT))
    wasm = Path(metadata["target_directory"]) / "wasm32-unknown-unknown/release/pylon_web.wasm"
    output.mkdir(parents=True, exist_ok=True)
    run("wasm-bindgen", str(wasm), "--target", "web", "--out-dir", str(output / "pkg"))
    for name in ("index.html", "style.css", "app.js", "worker.js", "source.js", "source-worker.js"):
        shutil.copy2(ROOT / "web" / name, output / name)
    shutil.copy2(ROOT / "LICENSE", output / "LICENSE")
    source_evidence(output)
    shutil.copy2(ROOT / "THIRD-PARTY-LICENSES.txt", output / "THIRD-PARTY-LICENSES.txt")
    def capture(*args):
        return subprocess.check_output(args, cwd=ROOT, text=True, encoding="utf-8").strip()
    provenance = {"commit": capture("git", "rev-parse", "HEAD"), "dirty": bool(capture("git", "status", "--porcelain")), "rust": capture("rustc", "--version"), "bindings": version, "source": "https://github.com/giodl73-repo/PYLON"}
    (output / "provenance.json").write_text(json.dumps(provenance, indent=2), encoding="utf-8")
    (output / ".nojekyll").touch()
    size = sum(path.stat().st_size for path in output.rglob("*") if path.is_file())
    if size >= 5_000_000:
        raise ValueError("Explorer exceeds its 5 MB delivery budget")
    print(f"Pages explorer: {size:,} bytes at {output}")


if __name__ == "__main__":
    main()
