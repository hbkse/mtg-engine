#!/usr/bin/env python3
"""What there is to know about a card before writing it: cost, types, Oracle
text (from data/sets/), Scryfall's rulings, where its file goes, and for each
line of its text the card in the store whose own line says the most similar
thing (the example to copy).

    python3 scripts/card_text.py "Dual Nature" "War Tax" ...
    python3 scripts/card_text.py --set pcy          # every card of a set
    python3 scripts/card_text.py --missing pcy      # those with no file yet

Scryfall publishes every ruling in one bulk file. It's downloaded once into
~/.cache/mtg-engine/, as Scryfall answers many requests at once, card by
card, with 429s. --refresh downloads it again, for a set newer than the copy.
"""
import collections
import glob
import gzip
import json
import math
import os
import re
import subprocess
import sys
import time
import unicodedata
import urllib.request

CACHE = os.path.expanduser("~/.cache/mtg-engine/rulings.json")
HEADERS = {"User-Agent": "card-data-fetch/1.0", "Accept": "application/json"}


def get(url):
    with urllib.request.urlopen(urllib.request.Request(url, headers=HEADERS), timeout=120) as r:
        return r.read()


def rulings(refresh):
    if refresh or not os.path.exists(CACHE):
        bulk = json.loads(get("https://api.scryfall.com/bulk-data/rulings"))
        time.sleep(0.2)
        by_card = {}
        for line in gzip.decompress(get(bulk["jsonl_download_uri"])).splitlines():
            r = json.loads(line)
            by_card.setdefault(r["oracle_id"], []).append(r["comment"])
        os.makedirs(os.path.dirname(CACHE), exist_ok=True)
        partial = f"{CACHE}.{os.getpid()}"
        with open(partial, "w") as f:
            json.dump(by_card, f)
        os.replace(partial, CACHE)
    with open(CACHE) as f:
        return json.load(f)


def paths(args):
    """Card name -> where its file goes; for a set code, its cards with none yet."""
    out = subprocess.run(
        ["cargo", "run", "-q", "-p", "mtg-engine-card-build", "--", "path", *args],
        check=True, capture_output=True, text=True).stdout
    return dict(line.split("\t") for line in out.splitlines())


def lines(card):
    """The lines of the card's text, without reminder text, its own name "~"."""
    for face in card.get("card_faces") or [card]:
        text = face.get("oracle_text") or ""
        for name in sorted({face["name"], face["name"].split(",")[0]}, key=len, reverse=True):
            text = text.replace(name, "~")
        for line in re.sub(r"\([^)]*\)", "", text).split("\n"):
            if line.strip():
                yield line.strip()


def stem(name):
    """The name of the card's file (crates/cards/README.md)."""
    plain = unicodedata.normalize("NFKD", name).encode("ascii", "ignore").decode()
    return re.sub(r"[^a-z0-9]+", "_", plain.lower().replace("'", "")).strip("_")


SAME = [(r"\{[wubrg]\}", "{c}"), (r"\{\d+\}", "{1}"), (r"\b(white|blue|black|red|green)\b", "colour"),
        (r"\b(plains|island|swamp|mountain|forest)s?\b", "basic"), (r"[+-]\d+/[+-]\d+", "+1/+1"),
        (r"\b(one|two|three|four|five|six|seven|\d+)\b", "2")]


def terms(line):
    """A line's words and pairs of neighbours, colours and numbers alike."""
    line = line.lower()
    for pattern, by in SAME:
        line = re.sub(pattern, by, line)
    words = ["^"] + re.findall(r"\{[^}]*\}|[+-]?\w+/[+-]?\w+|[\w'~]+|[:.]", line)
    return set(words) | set(zip(words, words[1:]))


class Lines:
    """Lines of cards (name, line), to find the one closest to another. A word or
    pair weighs more the rarer it is."""

    def __init__(self, lines):
        self.lines = [(name, line, terms(line)) for name, line in lines]
        self.at = collections.defaultdict(list)
        for i, (_, _, ts) in enumerate(self.lines):
            for t in ts:
                self.at[t].append(i)
        self.most = math.log(len(self.lines) + 1)
        self.sizes = [self.size(ts) for _, _, ts in self.lines]

    def weight(self, t):
        return math.log((len(self.lines) + 1) / len(self.at[t])) if t in self.at else self.most

    def size(self, ts):
        return math.sqrt(sum(self.weight(t) ** 2 for t in ts)) or 1

    def closest(self, line):
        ts, score = terms(line), collections.Counter()
        for t in ts:
            if t in self.at:
                w = self.weight(t) ** 2
                for i in self.at[t]:
                    score[i] += w
        size = self.size(ts)
        best = max(score, key=lambda i: score[i] / self.sizes[i], default=None)
        if best is None:
            return 0, "", ""
        return score[best] / self.sizes[best] / size, *self.lines[best][:2]


def store(cards):
    """Every line of the cards in the store, by the path of the card's file."""
    paths = {os.path.basename(p)[:-3]: p for p in glob.glob("crates/cards/sets/*/src/defs/*.rs")}
    written = {c["oracle_id"]: c for c in cards if stem(c["name"]) in paths}.values()
    return Lines([(paths[stem(c["name"])], line) for c in written for line in lines(c)])


def show(card, notes, path, known):
    for face in card.get("card_faces") or [card]:
        size = next((f"{face[a]}/{face[b]}" if b else f"[{face[a]}]"
                     for a, b in (("power", "toughness"), ("loyalty", None), ("defense", None)) if face.get(a)), "")
        print(f"## {face['name']}  {face.get('mana_cost') or ''}  {face.get('type_line') or card['type_line']}  {size}".rstrip())
        print(face.get("oracle_text") or "(no text)")
    print(f"  -> {path}")
    for line in lines(card):
        # Not for a keyword alone.
        score, like, text = known.closest(line) if len(line.split()) > 2 else (0, "", "")
        if like:
            print(f"  = {like.removeprefix('crates/cards/sets/')}: {text}")
    for note in notes:
        print(f"  * {note}")
    print()


def main(args):
    os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
    notes = rulings("--refresh" in args)
    args = [a for a in args if a != "--refresh"]
    cards, every = {}, []
    for path in sorted(glob.glob("data/sets/*.json")):
        with open(path) as f:
            entries = json.load(f)
        every += entries
        if args[:1] in (["--set"], ["--missing"]) and path != f"data/sets/{args[1]}.json":
            continue
        for card in entries:
            cards.setdefault(card["name"].lower(), card)
            cards.setdefault(card["name"].split(" // ")[0].lower(), card)
    known = store(every)
    if args[:1] == ["--missing"]:
        files = paths(args[1:])
        names = list(files)
    else:
        names = [c["name"] for c in cards.values()] if args[:1] == ["--set"] else args
        files = paths([cards[n.lower()]["name"] for n in names if n.lower() in cards])
    for name in dict.fromkeys(names):
        card = cards.get(name.lower())
        if card:
            show(card, notes.get(card["oracle_id"], []), files.get(card["name"]), known)
        else:
            print(f"## {name}: not in data/sets/\n")


if __name__ == "__main__":
    if not sys.argv[1:]:
        sys.exit(__doc__)
    main(sys.argv[1:])
