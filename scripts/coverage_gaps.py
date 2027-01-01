#!/usr/bin/env python3
"""coverage_gaps.py <export dir> [--oracle <oracle-cards.jsonl>] [--out <file>]

What the cards not yet implemented need from the engine, by bucket, measured
over the in-scope sets of the set index `data/index.json` (core sets and
expansions; `--all` adds masters and draft_innovation). Writes Markdown
(default `target/coverage-gaps.md`).

Inputs:
- `<export dir>`: `cargo run --example export_cards -- <dir>`; its
  `index.json` is the implemented cards.
- Scryfall's Oracle Cards bulk data (one object per oracle id, JSON lines),
  downloaded into `target/oracle-cards.jsonl` unless `--oracle` names a copy.
- Scryfall's list of ability words (rule 207.2c: no rules meaning, so never
  an engine gap), `crates/core/src/mechanics/` for the mechanics
  already built.

Each missing card falls in one bucket:
- needs a keyword mechanic: a keyword ability or action (Scryfall
  `keywords`, ability words removed) that no implemented card has and no
  module in `mechanics/` builds;
- needs a card layout no implemented card has (Scryfall `layout`);
- mechanic built, no card yet: its keywords' modules exist;
- candidate: every keyword and its layout already appear on implemented
  cards. Most of these are composition with the existing vocabulary; the
  scan of a set's texts (scan_missing.py) finds the ones that still need a smaller
  engine piece, which then go to `crates/cards/src/blocked.rs`.
"""
import gzip
import json
import re
import sys
import urllib.request
from collections import Counter, defaultdict
from pathlib import Path

HEADERS = {"User-Agent": "card-data-fetch/1.0", "Accept": "application/json"}
EXAMPLES = 4


def arg(flag, default=None):
    return sys.argv[sys.argv.index(flag) + 1] if flag in sys.argv else default


def oracle_cards(path):
    p = Path(path)
    if not p.exists():
        with urllib.request.urlopen(urllib.request.Request(
                "https://api.scryfall.com/bulk-data/oracle-cards", headers=HEADERS), timeout=30) as r:
            entry = json.load(r)
        url = entry.get("jsonl_download_uri") or entry["download_uri"]
        print(f"downloading {url}", file=sys.stderr)
        p.parent.mkdir(parents=True, exist_ok=True)
        with urllib.request.urlopen(urllib.request.Request(url, headers=HEADERS), timeout=300) as r:
            data = r.read()
        if url.endswith(".gz"):
            data = gzip.decompress(data)
        p.write_bytes(data)
    cards = {}
    with open(p, encoding="utf-8") as f:
        for line in f:
            line = line.strip().rstrip(",")
            if line.startswith("{"):
                c = json.loads(line)
                if "oracle_id" in c:
                    cards[c["oracle_id"]] = c
    return cards


def ability_words():
    url = "https://api.scryfall.com/catalog/ability-words"
    with urllib.request.urlopen(urllib.request.Request(url, headers=HEADERS), timeout=30) as r:
        return {w.lower() for w in json.load(r)["data"]}


def keyword_variants():
    """`Keyword` enum variants (`crates/core/src/ability/keywords.rs`) as module names:
    keywords the engine knows without a mechanics module (`SplitSecond`)."""
    src = Path("crates/core/src/ability/keywords.rs").read_text(encoding="utf-8")
    body = src.split("pub enum Keyword {", 1)[1].split("\n}", 1)[0]
    return {re.sub(r"(?<!^)(?=[A-Z])", "_", v).lower()
            for v in re.findall(r"^    ([A-Z][A-Za-z]*)\b", body, re.M)}


def module_name(keyword):
    return re.sub(r"[^a-z0-9]+", "_", keyword.lower()).strip("_")


def main():
    if len(sys.argv) < 2 or sys.argv[1].startswith("--"):
        sys.exit(__doc__)
    export = Path(sys.argv[1])
    out = Path(arg("--out", "target/coverage-gaps.md"))
    types = ("core", "expansion", "masters", "draft_innovation") if "--all" in sys.argv else ("core", "expansion")

    implemented = set(json.loads((export / "index.json").read_text()))
    index = json.loads(Path("data/index.json").read_text())
    cards = oracle_cards(arg("--oracle", "target/oracle-cards.jsonl"))
    words = ability_words()
    modules = {p.stem for p in Path("crates/core/src/mechanics").glob("*.rs")} | keyword_variants()

    scope = {}  # oracle id -> sets printing it, in index order (newest first)
    for s in index["sets"]:
        if s["set_type"] in types:
            for _, i in s.get("cards", []):
                scope.setdefault(index["cards"][i][0], []).append(s["code"].upper())

    implemented_kw, implemented_layouts = Counter(), Counter()
    for oid in implemented:
        if oid in cards:
            implemented_kw.update(cards[oid].get("keywords", []))
            implemented_layouts[cards[oid]["layout"]] += 1

    missing = [cards[o] for o in scope if o not in implemented and o in cards]
    unknown = [o for o in scope if o not in implemented and o not in cards]

    needs, layout_needs, built = defaultdict(list), defaultdict(list), defaultdict(list)
    candidates, alone = [], Counter()
    for c in missing:
        gaps = [k for k in c.get("keywords", [])
                if k.lower() not in words and not implemented_kw[k] and module_name(k) not in modules]
        idle = [k for k in c.get("keywords", [])
                if k.lower() not in words and not implemented_kw[k] and module_name(k) in modules]
        for k in gaps:
            needs[k].append(c)
        if len(gaps) == 1 and implemented_layouts[c["layout"]]:
            alone[gaps[0]] += 1
        if not implemented_layouts[c["layout"]]:
            layout_needs[c["layout"]].append(c)
        if gaps or not implemented_layouts[c["layout"]]:
            continue
        if idle:
            for k in idle:
                built[k].append(c)
        else:
            candidates.append(c)

    def names(cs):
        return ", ".join(c["name"] for c in cs[:EXAMPLES])

    blocked_mech = {c["oracle_id"] for cs in needs.values() for c in cs} | \
                   {c["oracle_id"] for cs in layout_needs.values() for c in cs}
    built_ids = {c["oracle_id"] for cs in built.values() for c in cs}
    n_scope = len(scope)
    n_impl = sum(1 for o in scope if o in implemented)

    L = []
    L.append("# Coverage gaps: what the missing cards need")
    L.append("")
    L.append("Generated by `scripts/coverage_gaps.py` (see its doc comment for how cards are bucketed); "
             "regenerate after adding cards or mechanics, don't edit by hand. "
             f"Scope: {' and '.join(types)} sets of `data/index.json`, unique cards (oracle ids).")
    L.append("")
    L.append("| | Cards |")
    L.append("|---|---:|")
    L.append(f"| In scope | {n_scope} |")
    L.append(f"| Implemented | {n_impl} ({100 * n_impl / n_scope:.1f}%) |")
    L.append(f"| Missing: needs a keyword mechanic or card layout not built | {len(blocked_mech)} |")
    L.append(f"| Missing: mechanic built, no card yet | {len(built_ids)} |")
    L.append(f"| Missing: candidates (keywords and layout already supported) | {len(candidates)} |")
    if unknown:
        L.append(f"| Not in the Oracle bulk data | {len(unknown)} |")
    L.append("")
    L.append("Candidates are not all composable today: a card's text can need a smaller engine piece "
             "(a predicate, a cost, a choice) no keyword names. A scan of the texts finds those card by "
             "card and blocks them in `crates/cards/src/blocked.rs`, where the progress page "
             "(`cargo run --example coverage -- --html`) groups them by missing piece.")
    L.append("")
    L.append("## Missing keyword mechanics")
    L.append("")
    L.append("Keyword abilities and actions (rules 701, 702) on missing cards that no implemented card "
             "has and no `crates/core/src/mechanics/` module builds, by how many cards need them. "
             "\"Alone\" counts the cards it is the only gap for (layout supported, no other missing keyword): "
             "what building it unblocks by itself.")
    L.append("")
    L.append("| Mechanic | Cards | Alone | Examples |")
    L.append("|---|---:|---:|---|")
    for k, cs in sorted(needs.items(), key=lambda kv: (-len(kv[1]), kv[0])):
        L.append(f"| {k} | {len(cs)} | {alone[k]} | {names(cs)} |")
    L.append("")
    if layout_needs:
        L.append("## Missing card layouts")
        L.append("")
        L.append("| Layout | Cards | Examples |")
        L.append("|---|---:|---|")
        for k, cs in sorted(layout_needs.items(), key=lambda kv: -len(kv[1])):
            L.append(f"| {k} | {len(cs)} | {names(cs)} |")
        L.append("")
    if built:
        L.append("## Mechanics built, no card yet")
        L.append("")
        L.append("| Mechanic | Cards | Examples |")
        L.append("|---|---:|---|")
        for k, cs in sorted(built.items(), key=lambda kv: -len(kv[1])):
            L.append(f"| {k} | {len(cs)} | {names(cs)} |")
        L.append("")
    L.append("## Candidates by set")
    L.append("")
    L.append("Each candidate counted once, in the newest in-scope set printing it.")
    L.append("")
    by_set = Counter(scope[c["oracle_id"]][0] for c in candidates)
    L.append("| Set | Candidates |")
    L.append("|---|---:|")
    for code, n in by_set.most_common():
        L.append(f"| {code} | {n} |")
    L.append("")
    out.write_text("\n".join(L), encoding="utf-8")
    print(f"wrote {out}: {len(candidates)} candidates, {len(blocked_mech)} need a mechanic or layout", file=sys.stderr)


if __name__ == "__main__":
    main()
