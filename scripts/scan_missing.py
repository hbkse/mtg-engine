#!/usr/bin/env python3
"""scan_missing.py: which of the missing cards say something no card in the
store says yet, across every core set and expansion or the sets named (any
set in data/sets/).

    python3 scripts/scan_missing.py                   # every set
    python3 scripts/scan_missing.py inv pls apc       # these sets
        [--below 0.6]   the similarity under which a line is doubtful
        [--counts]      per set, its missing cards and how many are doubtful

Prints each doubtful line of text, the least familiar first, with its
similarity (1: a card in the store says exactly this), the card, its set and
the closest line in the store. A line like it on several missing cards is
printed once, with the others' names: the engine pieces worth building first.

A card's text comes from Scryfall's bulk file, downloaded once into
~/.cache/mtg-engine/ (--refresh downloads it again), so sets not fetched
into data/sets/ yet are read too.
"""
import collections
import glob
import gzip
import json
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import card_text

CACHE = os.path.expanduser("~/.cache/mtg-engine/oracle-cards.jsonl")


def oracle_cards(refresh):
    if refresh or not os.path.exists(CACHE):
        bulk = json.loads(card_text.get("https://api.scryfall.com/bulk-data/oracle-cards"))
        data = card_text.get(bulk["jsonl_download_uri"])
        os.makedirs(os.path.dirname(CACHE), exist_ok=True)
        partial = f"{CACHE}.{os.getpid()}"
        with open(partial, "wb") as f:
            f.write(gzip.decompress(data))
        os.replace(partial, CACHE)
    with open(CACHE) as f:
        return {c["oracle_id"]: c for c in map(json.loads, f) if "oracle_id" in c}


def main(args):
    if {"-h", "--help"} & set(args):
        print(__doc__.strip())
        return
    os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
    counts, refresh = "--counts" in args, "--refresh" in args
    below = float(args[args.index("--below") + 1]) if "--below" in args else 0.6
    if "--below" in args:
        del args[args.index("--below"):][:2]
        args = [a for a in args if a != str(below)]
    sets = [a for a in args if not a.startswith("--") and not re.fullmatch(r"[\d.]+", a)]

    every = oracle_cards(refresh)
    written = {os.path.basename(p)[:-3] for p in glob.glob("crates/cards/sets/*/src/defs/*.rs")}
    left_out = set()
    for status in ("blocked", "excluded"):
        with open(f"crates/cards/src/{status}.rs") as f:
            left_out |= {c.lower() for c in re.findall(r"card: (?:ids::)?([A-Z0-9_]+)", f.read())}
    with open("data/index.json") as f:
        index = json.load(f)
    missing, home = [], {}
    for s in sorted(index["sets"], key=lambda s: s["released"]):
        oids = [index["cards"][i][0] for _, i in s.get("cards", [])]
        if s["code"] in sets and not oids and os.path.exists(f"data/sets/{s['code']}.json"):
            # A product the index lists without cards (Commander, eternal).
            with open(f"data/sets/{s['code']}.json") as f:
                oids = [c["oracle_id"] for c in json.load(f)]
        for oid in oids if s["set_type"] in ("core", "expansion") or s["code"] in sets else ():
            card = every.get(oid)
            if card is None or card["oracle_id"] in home:
                continue
            home[card["oracle_id"]] = s["code"]
            stem = card_text.stem(card["name"])
            if stem in written or stem in left_out:
                continue
            if not sets or s["code"] in sets:
                missing.append(card)
    store = card_text.Lines([(c["name"], line) for c in every.values() if card_text.stem(c["name"]) in written
                   for line in card_text.lines(c)])

    doubtful, per_set = [], collections.defaultdict(lambda: [0, 0])
    for card in missing:
        found = [(*store.closest(line), line, card) for line in card_text.lines(card)]
        new = [f for f in found if f[0] < below]
        doubtful += new
        code = home[card["oracle_id"]]
        per_set[code][0] += 1
        per_set[code][1] += bool(new)
    print(f"{len(missing)} missing cards, {len({c['oracle_id'] for *_, c in doubtful})} doubtful")
    if counts:
        for code, (n, new) in per_set.items():
            print(f"{code}: {n} missing, {new} doubtful")
        return
    # The same wording on several missing cards is one row.
    rows = []
    for score, name, like, line, card in sorted(doubtful, key=lambda d: d[0]):
        ts = card_text.terms(line)
        for row in rows:
            if len(ts & row[0]) > 0.7 * len(ts | row[0]):
                row[1].append(card)
                break
        else:
            rows.append((ts, [card], score, line, name, like))
    for _, cards, score, line, name, like in rows:
        who = "; ".join(f"{c['name']} ({home[c['oracle_id']]})" for c in cards)
        print(f"{score:.2f} {who}: {line}\n     = {name}: {like}")


if __name__ == "__main__":
    main(sys.argv[1:])
