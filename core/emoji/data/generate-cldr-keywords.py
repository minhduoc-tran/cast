#!/usr/bin/env python3
"""Builds cldr-keywords.tsv: search keywords for each emoji, English and
Vietnamese, from the Unicode CLDR annotations (cldr-json on GitHub).

Usage: python3 generate-cldr-keywords.py <dir with the 4 downloaded JSON files>
Files: annotations-{en,vi}.json (cldr-annotations-full) and
       derived-{en,vi}.json (cldr-annotations-derived-full).

One line per emoji: emoji (without U+FE0F) TAB English words TAB Vietnamese
words, words separated by "|". Skin-tone variants are left out: the picker
shows the default tone only.
"""
import json
import sys
from pathlib import Path

SKIN_TONES = {chr(c) for c in range(0x1F3FB, 0x1F400)}


def load(path, root):
    return json.loads(Path(path).read_text())[root]["annotations"]


def words(entry):
    seen, out = set(), []
    for word in entry.get("tts", []) + entry.get("default", []):
        word = word.strip().replace("|", " ").replace("\t", " ")
        if word and word.lower() not in seen:
            seen.add(word.lower())
            out.append(word)
    return "|".join(out)


def main(folder):
    folder = Path(folder)
    per_language = {}
    for lang in ("en", "vi"):
        merged = load(folder / f"derived-{lang}.json", "annotationsDerived")
        merged.update(load(folder / f"annotations-{lang}.json", "annotations"))
        per_language[lang] = merged
    lines = []
    for emoji in sorted(set(per_language["en"]) | set(per_language["vi"])):
        if SKIN_TONES & set(emoji):
            continue
        en = words(per_language["en"].get(emoji, {}))
        vi = words(per_language["vi"].get(emoji, {}))
        lines.append(f"{emoji.replace(chr(0xFE0F), '')}\t{en}\t{vi}")
    out = Path(__file__).with_name("cldr-keywords.tsv")
    out.write_text("\n".join(lines) + "\n")
    print(f"{len(lines)} emoji -> {out} ({out.stat().st_size // 1024} KB)")


if __name__ == "__main__":
    main(sys.argv[1])
