import importlib.util
import shutil
import struct
import subprocess
import tempfile
import unittest
import zipfile
from pathlib import Path
from unittest.mock import patch

import bundle
from common import ROOT, copy_public_files


class BundleTests(unittest.TestCase):
    def setUp(self):
        # target itself belongs to mbx; fixtures always use unique children.
        (ROOT / "target").mkdir(exist_ok=True)
        self.temporary = tempfile.TemporaryDirectory(prefix="packaging-test-", dir=ROOT / "target")
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)

    def test_bundled_mpv_rejects_old_or_unverifiable_package_versions(self):
        for version in ("0.41.0", "1:0.41.0-7", "0.9.0", "0.42.0-rc1",
                        "HEAD", "", "2.5.0\n0.41.0"):
            with self.subTest(version=version), self.assertRaisesRegex(ValueError, "0.42.0"):
                bundle.require_mpv_version(version)

    def test_windows_dependency_graph_includes_transitive_dlls_and_stops_at_system(self):
        prefix = self.root / "ucrt64"
        (prefix / "bin").mkdir(parents=True)
        system = self.root / "System32"
        system.mkdir()
        for name in ["libmpv-2.dll", "libavcodec.dll"]:
            (prefix / "bin" / name).touch()
        (system / "KERNEL32.dll").touch()
        binary = self.root / "ytnative.exe"
        imports = {
            "ytnative.exe": "DLL Name: LIBMPV-2.dll\nDLL Name: KERNEL32.dll",
            "libmpv-2.dll": "DLL Name: libavcodec.dll\nDLL Name: api-ms-win-core-test.dll",
            "libavcodec.dll": "DLL Name: libmpv-2.dll",
        }
        actual = bundle.collect_dlls(binary, prefix, system, lambda path: imports[path.name])
        self.assertEqual({path.name for path in actual}, {"libmpv-2.dll", "libavcodec.dll"})

    def test_missing_non_system_windows_dependency_fails_instead_of_shipping(self):
        with self.assertRaisesRegex(ValueError, "Unresolved runtime DLL"):
            bundle.collect_dlls(self.root / "app.exe", self.root, self.root,
                                lambda _: "DLL Name: missing.dll")

    def test_windows_zip_keeps_full_semver_filename_and_package_tree(self):
        directory = self.root / "ytnative-v0.1.0-x86_64-pc-windows-gnu"
        directory.mkdir()
        (directory / "ytnative.exe").write_bytes(b"synthetic executable")
        path = bundle.archive(directory)
        self.assertEqual(path.name, directory.name + ".zip")
        with zipfile.ZipFile(path) as archive:
            self.assertEqual(archive.read(f"{directory.name}/ytnative.exe"), b"synthetic executable")

    def test_platform_icons_are_the_mark_at_every_size_the_systems_ask_for(self):
        spec = importlib.util.spec_from_file_location("icons", ROOT / "tools/icons.py")
        icons = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(icons)
        ico = (ROOT / "packaging/icons/ytnative.ico").read_bytes()
        reserved, kind, count = struct.unpack_from("<HHH", ico)
        self.assertEqual((reserved, kind, count), (0, 1, len(icons.ICO_SIZES)))
        sizes = [struct.unpack_from("<B", ico, 6 + 16 * index)[0] or 256 for index in range(count)]
        self.assertEqual(sizes, icons.ICO_SIZES)

    def test_package_keeps_readme_installation_links_and_dependency_notices(self):
        directory = self.root / "package"
        copy_public_files(directory)
        for path in ["docs/install.md", "NOTICE.md", "CHANGELOG.md",
                     "assets/icons/LICENSE.txt", "assets/fonts/NotoEmoji-LICENSE.txt",
                     "assets/fonts/NotoFallback-LICENSE.txt", "assets/fonts/OpenMoji-LICENSE.txt"]:
            with self.subTest(path=path):
                self.assertEqual((directory / path).read_bytes(), (ROOT / path).read_bytes())


if __name__ == "__main__":
    unittest.main()
