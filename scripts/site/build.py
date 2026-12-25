#!/usr/bin/env python3
"""Builds the website: the page and the guide, in English and Spanish.

    build.py <folder> [version]

With a version, the links go to the files of that release; without one, the
page says that there is none yet. Ends with an error when a link of the site
leads nowhere, or when a page would load something from another place.
Needs markdown-it-py.
"""

import html
import re
import shutil
import sys
import tomllib
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import unquote, urlsplit

from markdown_it import MarkdownIt

ROOT = Path(__file__).resolve().parents[2]
SITE = ROOT / "site"
TABLE = {"en": "Table", "es": "Tabla"}
PROJECT = "https://github.com/sanchezfauste/fauste-audio-inspector"


def fill(template, values):
    """Every {{name}} by its value; one without a value is an error."""
    return re.sub(r"\{\{(\w+)\}\}", lambda found: values[found[1]], template)


def anchor(title):
    """The name that GitHub gives to a heading: links work in both places."""
    return re.sub(r"[^\w\- ]", "", title.lower()).replace(" ", "-")


def guide(language):
    source = (ROOT / f"docs/user/guide.{language}.md").read_text(encoding="utf-8")
    markdown = MarkdownIt("commonmark").enable("table")
    tokens = markdown.parse(source)
    for before, token in zip(tokens, tokens[1:]):
        if before.type == "heading_open":
            before.attrSet("id", anchor(token.content))
        for child in token.children or []:
            link = str(child.attrs.get("href", ""))
            if child.type != "link_open" or urlsplit(link).scheme or link.startswith("#"):
                continue
            other = re.fullmatch(r"guide\.(\w+)\.md", link)
            place = (ROOT / "docs/user" / link.split("#")[0]).resolve()
            if not place.exists():
                sys.exit(f"guide.{language}.md: {link} leads nowhere")
            child.attrs["href"] = (
                f"../{other[1]}/guide.html" if other else f"{PROJECT}/blob/master/{place.relative_to(ROOT)}"
            )
    body = markdown.renderer.render(tokens, markdown.options, {})
    # What scrolls has to be reached with the keyboard, and has a name.
    name = html.escape(TABLE[language], quote=True)
    scrolls = f'<div class="table" role="region" tabindex="0" aria-label="{name}"><table>'
    body = body.replace("<table>", scrolls).replace("</table>", "</table></div>")
    return f'<article class="guide">\n{body}</article>'


def downloads(texts, version):
    if not version:
        return f'<p class="text">{texts["none_yet"]}</p>'
    base = f"{PROJECT}/releases/download/v{version}/fauste-audio-inspector-{version}"

    def row(system, files):
        links = " ".join(f'<a href="{base}-{end}">{name}</a>' for name, end in files)
        return f"<li><span>{system}</span> <span>{links}</span></li>"

    linux = [("deb", "deb"), ("rpm", "rpm"), ("AppImage", "AppImage")]
    rows = [
        row(texts["windows"], [("msi", "x86_64.msi")]),
        row(texts["macos"], [("dmg", "macos-universal.dmg")]),
        *(row(f"Linux {arch}", [(name, f"{arch}.{end}") for name, end in linux]) for arch in ("x86_64", "aarch64")),
    ]
    return (
        f'<p class="text">{texts["version"].format(version=version)} {texts["unsigned"]}</p>\n'
        f'<ul class="downloads">{"".join(rows)}</ul>\n'
        f'<p><a href="{PROJECT}/releases/tag/v{version}">{texts["all_files"]}</a></p>'
    )


class Page(HTMLParser):
    """What a page is made of, and where it leads."""

    def __init__(self, path):
        super().__init__()
        self.ids, self.links, self.loads = set(), [], []
        self.feed(path.read_text(encoding="utf-8"))

    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
        self.ids.add(attrs.get("id"))
        if "src" in attrs:
            self.loads.append(attrs["src"])
        if "href" in attrs:
            loaded = tag == "link" and attrs.get("rel") != "alternate"
            (self.loads if loaded else self.links).append(attrs["href"])


def problems(out):
    pages = {path.resolve(): Page(path) for path in out.rglob("*.html")}
    for path, page in pages.items():
        name = path.relative_to(out.resolve())
        for load in page.loads:
            if urlsplit(load).scheme or urlsplit(load).netloc:
                yield f"{name}: loads {load}"
        for link in page.loads + page.links:
            parts = urlsplit(link)
            if parts.scheme or parts.netloc:
                continue
            target = (path.parent / unquote(parts.path)).resolve() if parts.path else path
            target = target / "index.html" if target.is_dir() else target
            if not target.is_file():
                yield f"{name}: {link} leads nowhere"
            elif parts.fragment and unquote(parts.fragment) not in pages[target].ids:
                yield f"{name}: {link} has no such part"


def main():
    out = Path(sys.argv[1])
    version = sys.argv[2].removeprefix("v") if len(sys.argv) > 2 else ""
    page = (SITE / "page.html").read_text(encoding="utf-8")
    home = (SITE / "home.html").read_text(encoding="utf-8")
    texts = {tag: tomllib.loads((SITE / f"{tag}.toml").read_text(encoding="utf-8")) for tag in ("en", "es")}
    if texts["en"].keys() != texts["es"].keys():
        sys.exit(f"only in one language: {texts['en'].keys() ^ texts['es'].keys()}")

    for tag, own in texts.items():
        folder = out / tag
        folder.mkdir(parents=True, exist_ok=True)
        for picture in ("window", "spectrogram"):
            shutil.copy(SITE / f"pictures/{picture}-{tag}.webp", folder)
        main_part = fill(home, own | {"downloads": downloads(own, version)})
        (folder / "index.html").write_text(fill(page, own | {"page": "", "main": main_part}), encoding="utf-8")
        own = own | {"title": own["guide_title"], "page": "guide.html", "main": guide(tag)}
        (folder / "guide.html").write_text(fill(page, own), encoding="utf-8")
    for file in ("index.html", "style.css"):
        shutil.copy(SITE / file, out)
    shutil.copy(ROOT / "crates/fi-app/assets/icon.svg", out)

    found = list(problems(out))
    if found:
        sys.exit("\n".join(found))
    print(f"the website is in {out}")


if __name__ == "__main__":
    main()
