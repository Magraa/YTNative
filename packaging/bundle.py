"""Collect a Windows build, its DLLs and their licences into one folder and ZIP.

Reads the DLLs from an MSYS2 UCRT64 installation. Before giving the result to
anyone else, provide the matching sources too (GPL-3.0, see NOTICE.md).
"""

import argparse
import json
import os
import re
import shutil
import subprocess
import zipfile
from pathlib import Path

from common import ROOT, check, copy_public_files


def run(*args):
    return subprocess.check_output([str(arg) for arg in args], text=True)


def msys_inventory(owners):
    database = Path(run("cygpath", "-m", "/var/lib/pacman/local").strip())
    result = []
    for owner in sorted(owners):
        name, version = run("pacman", "-Q", owner).split()
        text = (database / f"{name}-{version}" / "desc").read_text(encoding="utf-8")
        metadata = {}
        for block in text.split("\n\n"):
            lines = block.strip().splitlines()
            if lines and lines[0].startswith("%"):
                metadata[lines[0].strip("%")] = lines[1:]
        base = metadata.get("BASE", [None])[0]
        if not base or metadata.get("VERSION") != [version]:
            raise ValueError("MSYS2 installed source identity is incomplete")
        result.append({"name": name, "version": version, "base": base,
                       "license": metadata.get("LICENSE", []), "installed_metadata": text})
    return result


def require_mpv_version(version):
    """Reject native candidates whose bundled mpv predates the playback fixes."""
    match = re.fullmatch(r"(?:\d+:)?(\d+)\.(\d+)\.(\d+)(?:[-_]\d+)?", version)
    if match is None or tuple(map(int, match.groups())) < (0, 42, 0):
        raise ValueError("Bundled libmpv must be version 0.42.0 or newer")


def dll_imports(text):
    return re.findall(r"DLL Name:\s+([^\s]+)", text)


def collect_dlls(binary, prefix, system, inspect):
    """Resolve non-system dependencies transitively; never guess missing DLLs."""
    available = {path.name.lower(): path for path in (prefix / "bin").glob("*.dll")}
    system_names = {path.name.lower() for path in system.glob("*.dll")}
    queue = [binary]
    found = {}
    while queue:
        for name in dll_imports(inspect(queue.pop())):
            key = name.lower()
            if key in found:
                continue
            # Prefer the UCRT distribution when it also provides a library.
            if key in available:
                found[key] = available[key]
                queue.append(available[key])
            elif key not in system_names and not key.startswith(("api-ms-win-", "ext-ms-win-")):
                raise ValueError(f"Unresolved runtime DLL: {name}")
    return sorted(found.values())


def windows(binary, prefix, dist):
    current = check()
    directory = dist / f"ytnative-v{current}-x86_64-pc-windows-gnu"
    directory.mkdir(parents=True, exist_ok=False)
    shutil.copy2(binary, directory / "ytnative.exe")
    system = Path(os.environ["SystemRoot"]) / "System32"
    libraries = collect_dlls(binary, prefix, system,
                            lambda path: run(prefix / "bin/objdump.exe", "-p", path))
    if not any("mpv" in library.name.lower() for library in libraries):
        raise ValueError("The Windows candidate must bundle libmpv")
    owners = set()
    for library in libraries:
        owner = run("pacman", "-Qqo", f"/{prefix.name}/bin/{library.name}").strip()
        if "mpv" in library.name.lower():
            require_mpv_version(run("pacman", "-Q", owner).split()[1])
        shutil.copy2(library, directory / library.name)
        owners.add(owner)
    inventory = run("pacman", "-Qi", *sorted(owners))
    (directory / "native-dependencies.txt").write_text(inventory)
    (directory / "native-dependencies.json").write_text(json.dumps({
        "packages": msys_inventory(owners),
        "libraries": [path.name for path in libraries],
    }, indent=2))
    licenses = prefix / "share/licenses"
    if not licenses.is_dir():
        raise ValueError("MSYS2 native dependency notices are missing")
    shutil.copytree(licenses, directory / "native-licenses")
    copy_public_files(directory)
    (directory / "INSTALL.txt").write_text(
        "YTNative for Windows x86_64. Extract the entire ZIP, then run ytnative.exe.\n"
        "libmpv 0.42+ and its imported DLLs are included; keep them beside the executable.\n"
        "Install current yt-dlp and Deno separately and make them available on PATH.\n"
        "Browser-session import additionally needs Python with the yt_dlp module.\n"
        "This package has no publisher signature.\n"
    )
    return directory


def archive(directory):
    output = directory.parent / f"{directory.name}.zip"
    with zipfile.ZipFile(output, "x", zipfile.ZIP_DEFLATED) as bundle:
        for path in sorted(directory.rglob("*")):
            if path.is_file():
                bundle.write(path, path.relative_to(directory.parent))
    return output


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", required=True, type=Path)
    parser.add_argument("--prefix", required=True, type=Path, help="The MSYS2 UCRT64 folder")
    args = parser.parse_args()
    dist = ROOT / "dist"
    dist.mkdir(exist_ok=True)
    directory = windows(args.binary.resolve(), args.prefix.resolve(), dist)
    print(archive(directory))
