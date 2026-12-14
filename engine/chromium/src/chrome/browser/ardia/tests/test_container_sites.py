import pathlib
import shutil
import subprocess
import tempfile
import unittest


TESTS = pathlib.Path(__file__).resolve().parent
ROOT = TESTS.parent
STUBS = TESTS / "container_sites"
SOURCES = [ROOT / "ac_container_sites.cc"]


class ContainerSitesTests(unittest.TestCase):
    @unittest.skipUnless(shutil.which("clang++"), "clang++ is required")
    def test_container_pages_keep_container_storage_even_when_blank(self):
        with tempfile.TemporaryDirectory(prefix="ardia-container-sites-") as directory:
            executable = pathlib.Path(directory) / "container-sites"
            compiled = subprocess.run([
                "clang++", "-std=c++20", "-Wall", "-Wextra", "-Werror", "-g",
                "-fsanitize=address,undefined", "-fno-sanitize-recover=undefined", "-fno-omit-frame-pointer",
                "-I", str(STUBS), "-I", str(ROOT.parents[2]),
                *map(str, SOURCES), str(STUBS / "scenarios.cc"), "-o", str(executable),
            ], capture_output=True, text=True, timeout=180)
            self.assertEqual(compiled.returncode, 0, compiled.stderr)
            result = subprocess.run([str(executable)], capture_output=True, text=True, timeout=60)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertIn("container site scenarios passed", result.stdout)


if __name__ == "__main__":
    unittest.main()
