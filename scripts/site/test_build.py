"""Tests of build.py: python3 -m unittest discover -s scripts/site"""

import tempfile
import unittest
from pathlib import Path

import build


def site(page):
    folder = Path(tempfile.mkdtemp())
    (folder / "index.html").write_text(page, encoding="utf-8")
    return list(build.problems(folder))


class Build(unittest.TestCase):
    def test_a_good_page_has_no_problems(self):
        self.assertEqual(site('<h2 id="a">A</h2><a href="#a">a</a> <a href="https://example.org">b</a>'), [])

    def test_a_link_that_leads_nowhere_is_found(self):
        self.assertEqual(site('<a href="other.html">a</a>'), ["index.html: other.html leads nowhere"])
        self.assertEqual(site('<a href="#other">a</a>'), ["index.html: #other has no such part"])

    def test_nothing_comes_from_another_place(self):
        for page in ('<script src="https://example.org/a.js"></script>', '<img src="//example.org/a.png">'):
            self.assertEqual(len(site(page)), 1, page)

    def test_headings_are_named_as_on_github(self):
        self.assertEqual(build.anchor("¿Cómo está masterizado?"), "cómo-está-masterizado")

    def test_a_wide_table_is_reached_with_the_keyboard(self):
        for language in ("en", "es"):
            page = build.guide(language)
            self.assertEqual(page.count("<table>"), page.count('role="region" tabindex="0" aria-label="'))

    def test_the_files_of_a_release_are_named_as_they_are_built(self):
        texts = build.tomllib.loads((build.SITE / "en.toml").read_text(encoding="utf-8"))
        links = build.downloads(texts, "1.2.3")
        for script in ("linux", "macos", "windows"):
            source = (build.ROOT / f"scripts/package/{script}.sh").read_text(encoding="utf-8")
            for end in build.re.findall(r"fauste-audio-inspector-\$\{version\}-([\w${}-]+\.\w+)\"", source):
                for arch in ("x86_64", "aarch64"):
                    self.assertIn(f"v1.2.3/fauste-audio-inspector-1.2.3-{end.replace('${arch}', arch)}", links)
        self.assertNotIn("releases/download", build.downloads(texts, ""))


if __name__ == "__main__":
    unittest.main()
