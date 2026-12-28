"""What the packaging scripts share: the version and the files that travel with a build."""

import re
import shutil
import subprocess
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PUBLIC_FILES = [
    "README.md", "CHANGELOG.md", "LICENSE", "NOTICE.md", "THIRD_PARTY_NOTICES.md",
    "docs/install.md", "docs/user-guide.md",
    "assets/icons/LICENSE.txt", "assets/fonts/NotoEmoji-LICENSE.txt",
    "assets/fonts/NotoFallback-LICENSE.txt", "assets/fonts/OpenMoji-LICENSE.txt",
]


def workspace_package(root=ROOT):
    """The workspace's shared package fields (version, license, rust-version)."""
    return tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]["package"]


def forbidden_path(name):
    parts = Path(name).parts
    return any(part in {"rustypipe_reports", "target", ".env", "cookies.txt"} or part.startswith(".env.")
               for part in parts)


def check(root=ROOT):
    """The version, once everything that names it agrees and nothing private is tracked."""
    current = workspace_package(root)["version"]
    lock = tomllib.loads((root / "Cargo.lock").read_text(encoding="utf-8"))
    package = next(item for item in lock["package"] if item["name"] == "ytnative")
    if package["version"] != current:
        raise ValueError("Cargo.lock version does not match Cargo.toml")
    changelog = (root / "CHANGELOG.md").read_text(encoding="utf-8")
    if not re.search(rf"^## \[?{re.escape(current)}\]?(?: |$)", changelog, re.MULTILINE):
        raise ValueError("Changelog requires an entry for this version")
    if workspace_package(root)["license"] != "GPL-3.0-only" or not (root / "LICENSE").is_file():
        raise ValueError("The GPL-3.0-only LICENSE is required")
    names = subprocess.check_output(["git", "ls-files", "-z"], cwd=root).decode().split("\0")
    if any(forbidden_path(name) for name in names if name):
        raise ValueError("Generated reports, credentials or build output are tracked")
    return current


def copy_public_files(directory):
    for item in PUBLIC_FILES:
        output = directory / item
        output.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(ROOT / item, output)


if __name__ == "__main__":
    print(check())
