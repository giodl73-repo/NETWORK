"""Fingerprint the qualified NETWORK workbenches assembled for Pages."""

import hashlib
import json
import subprocess
from pathlib import Path, PurePosixPath

ROOT = Path(__file__).resolve().parents[1]
PUBLIC_BASE = "https://giodl73-repo.github.io/NETWORK/workbenches/"


def git_revision(ref):
    return subprocess.check_output(["git", "rev-parse", "--verify", ref], cwd=ROOT, text=True).strip()


def write_receipts(catalog, destination):
    revision = git_revision("HEAD")
    for project in catalog["projects"]:
        url = project["workbench"]
        if url is None:
            continue
        project_path = project["path"]
        name = PurePosixPath(project_path).name
        prefix = PUBLIC_BASE + name + "/"
        if not url.startswith(prefix):
            raise ValueError(f"Unexpected hosted URL for {project['id']}: {url}")
        site = destination / name
        entry = url.removeprefix(prefix) + "index.html"
        files = {}
        for path in sorted(site.rglob("*")):
            if path.is_symlink():
                raise ValueError(f"Unexpected symbolic link in the public runtime: {path}")
            if path.is_file() and path.name != ".nojekyll":
                data = path.read_bytes()
                files[path.relative_to(site).as_posix()] = {
                    "bytes": len(data),
                    "sha256": hashlib.sha256(data).hexdigest(),
                }
        if entry not in files or not any(path.endswith(".wasm") for path in files):
            raise ValueError(f"{project['id']} is missing its staged entry page or WASM")
        receipt = {
            "schema": "network.workbench-runtime.v1",
            "workbench": project["id"],
            "entry_url": url,
            "host_revision": revision,
            "source_tree": git_revision(f"{revision}:{project_path}"),
            "files": files,
        }
        (destination / f"{name}-runtime.json").write_text(
            json.dumps(receipt, indent=2) + "\n", encoding="utf-8"
        )


if __name__ == "__main__":
    write_receipts(
        json.loads((ROOT / "projects/catalog.json").read_text(encoding="utf-8")),
        ROOT / "web/workbenches",
    )
