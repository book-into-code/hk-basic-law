"""Optional maintenance tool. The checked-in WOFF2 subsets keep ordinary builds offline."""
import hashlib
import json
from pathlib import Path
import re
import sys
from tempfile import TemporaryDirectory
from urllib.request import urlopen

from fontTools import subset
from fontTools.ttLib import TTFont

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
REV = "ba5b6e57f9ba58c967fbe54dafb5eaa12fcc77c9"
SOURCES = {
    "HK": "d1bbe703d08fdd694873649a2588a78861ac0f6c",
    "SC": "eab063faf229160a52d3760f5555150e4eb9e5bf",
}


def glyphs():
    strings = []
    for folder, suffixes in [("src", {".rs"}), ("web", {".js", ".html"})]:
        for path in (ROOT / folder).rglob("*"):
            if path.suffix in suffixes:
                strings.append(path.read_text(encoding="utf-8"))
    strings.append((ROOT / "examples/reader.rs").read_text(encoding="utf-8"))
    mapping = json.loads((ROOT / "web/zh-HK.json").read_text(encoding="utf-8"))
    raw = "\n".join(strings)
    chars = set(re.findall(r"[\u3400-\u9fff]", raw))
    pairs = dict(" ".join(mapping["characters"]).split())
    hk = {pairs.get(c, c) for c in chars}
    for key, translated in mapping["phrases"].items():
        if key in raw:
            hk.update(translated)
    punctuation = set("　，。、？！：；「」『』《》〈〉（）【】…—“”‘’·")
    return {"HK": hk | punctuation, "SC": chars | punctuation}


def make_subset(directory, region, required):
    source = directory / f"{region}.ttf"
    if not source.is_file():
        path = f"ofl/notoserif{region.lower()}/NotoSerif{region}%5Bwght%5D.ttf"
        with urlopen(f"https://raw.githubusercontent.com/google/fonts/{REV}/{path}", timeout=90) as response:
            source.write_bytes(response.read())
    raw = source.read_bytes()
    digest = hashlib.sha1(f"blob {len(raw)}\0".encode() + raw).hexdigest()
    if digest != SOURCES[region]:
        raise ValueError(f"Unexpected upstream font {source}")
    font = TTFont(source, recalcTimestamp=False)
    missing = required - set(map(chr, font.getBestCmap()))
    if missing:
        raise ValueError(f"{region} missing glyphs: {''.join(sorted(missing))}")
    options = subset.Options()
    options.hinting = False
    options.name_IDs = ["*"]
    options.name_languages = ["*"]
    options.layout_features = ["ccmp", "locl", "kern"]
    subsetter = subset.Subsetter(options=options)
    subsetter.populate(text="".join(sorted(required)))
    subsetter.subset(font)
    # Subsets use their own family name. Copyright and OFL notices stay in the name table.
    family = "Basic Law Serif " + region
    for entry in font["name"].names:
        new_name = {
            1: family, 3: family + " Subset", 4: family,
            6: family.replace(" ", "") + "-Regular", 16: family,
            25: family.replace(" ", ""),
        }.get(entry.nameID)
        if new_name:
            entry.string = new_name.encode(entry.getEncoding())
    font.flavor = "woff2"
    path = HERE / f"serif-{region.lower()}.woff2"
    font.save(path)
    print(f"{path.name}: {len(required)} characters, {path.stat().st_size} bytes")


def check_subset(region, required):
    path = HERE / f"serif-{region.lower()}.woff2"
    with TTFont(path) as font:
        missing = required - set(map(chr, font.getBestCmap()))
        if missing:
            raise ValueError(f"{region} missing glyphs: {''.join(sorted(missing))}")
        if font["name"].getDebugName(1) != "Basic Law Serif " + region:
            raise ValueError(f"{region} unexpected subset family")
    print(f"{path.name}: all {len(required)} required characters covered")


if __name__ == "__main__":
    if len(sys.argv) > 2:
        sys.exit("usage: python subset.py [--check | directory-with-ttfs]")
    with TemporaryDirectory() as temp:
        inputs = Path(sys.argv[1]) if len(sys.argv) == 2 else Path(temp)
        for language, names in glyphs().items():
            if sys.argv[1:] != ["--check"]:
                make_subset(inputs, language, names)
            check_subset(language, names)
