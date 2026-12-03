#!/usr/bin/env python3
"""Exercise dependency resolution from the packaged crate, outside its workspace.

The repository lock is insufficient evidence for a library security update:
consumers may already lock a vulnerable semver-compatible release. Run in the
existing package CI job after `cargo publish --dry-run`, never publish anything.
"""

import json
from pathlib import Path
import subprocess
import tempfile
import tomllib


def cargo(directory, *arguments):
    return subprocess.check_output(
        ["cargo", *arguments], cwd=directory, text=True
    )


def main():
    root = Path(__file__).resolve().parents[2]
    version = tomllib.loads((root / "Cargo.toml").read_text())["workspace"]["package"]["version"]
    package = root / "target" / "package" / f"contextgraph-types-{version}"
    if not (package / "Cargo.toml").is_file():
        raise SystemExit("Run the package dry-run first: packaged Cargo.toml missing")

    # Every case starts with a real affected consumer lock. The final manifest
    # contains only the packaged library, so its own constraint must repair it.
    for feature in [None, "attestation", "record-attestation"]:
        with tempfile.TemporaryDirectory(prefix="cgp-floor-") as directory:
            directory = Path(directory)
            (directory / "src").mkdir()
            (directory / "src/lib.rs").write_text("")
            manifest = directory / "Cargo.toml"
            header = '[package]\nname = "floor-consumer"\nversion = "0.0.0"\nedition = "2024"\n[dependencies]\n'
            manifest.write_text(header + 'curve25519-dalek = "5"\n')
            cargo(directory, "generate-lockfile")
            cargo(directory, "update", "-p", "curve25519-dalek", "--precise", "5.0.0")
            features = [] if feature is None else [feature]
            manifest.write_text(
                header + "contextgraph-types = { path = " + json.dumps(str(package))
                + ", default-features = false, features = " + json.dumps(features) + " }\n"
            )
            graph = json.loads(cargo(directory, "metadata", "--format-version", "1"))
            selected = {
                item["version"] for item in graph["packages"]
                if item["name"] == "curve25519-dalek"
            }
            if feature is None:
                if selected:
                    raise SystemExit(f"Wire-only consumers gained Curve25519: {selected}")
            elif not selected or any(
                tuple(int(part) for part in version.split(".")[:3]) < (5, 1, 0)
                for version in selected
            ):
                raise SystemExit(f"{feature} retained an affected dependency: {selected}")
            print(f"PASS {feature or 'wire-only'}: Curve25519 versions {sorted(selected)}")


if __name__ == "__main__":
    main()
