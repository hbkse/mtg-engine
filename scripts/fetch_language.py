#!/usr/bin/env python3
"""Fetch the cards' words in a language from Scryfall, as a card-text pack.

    python3 scripts/fetch_language.py <lang>      e.g. ja

writes data/languages/<lang>.json, the card text half of a language pack
(the engine's own words are the catalog, languages/<lang>/*.ftl): each
English name, type line, rules-text paragraph and subtype the engine shows,
mapped to the official printed wording in that language (Scryfall's
`printed_name`, `printed_type_line`, `printed_text`), in the shape of
`i18n::CardText` (crates/core/src/i18n/mod.rs):

    {"names": {...}, "type_lines": {...}, "text": {...}, "subtypes": {...},
     "images": {oracle id: Scryfall id of the printing in that language}}

Only cards and tokens in data/sets and data/tokens (the ones the engine has
data for) are kept. For each, the newest printing in the language is used.
A card's text is taken paragraph by paragraph, paired with the English
Oracle text's paragraphs, only when both have as many: printed text from
before an errata may be split differently, and a mismatched pairing would
put the wrong words on an ability. A subtype is paired from type lines with
as many subtypes in both; the pairing most cards agree on wins. Anything
missing shows in English.

Printed text is the text as printed: an Oracle errata after the printing
isn't in it.
"""

import json
import os
import sys
import time
from collections import Counter, defaultdict

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fetch_cards import search  # noqa: E402

OUT_DIR = "data/languages"


def known_oracle_ids():
    """The oracle ids of every card and token the engine has data for."""
    ids = set()
    for d in ("data/sets", "data/tokens"):
        if not os.path.isdir(d):
            continue
        for f in os.listdir(d):
            if f.endswith(".json"):
                with open(os.path.join(d, f)) as fh:
                    for c in json.load(fh):
                        if c.get("oracle_id"):
                            ids.add(c["oracle_id"])
                        for face in c.get("card_faces") or []:
                            if face.get("oracle_id"):
                                ids.add(face["oracle_id"])
    return ids


def faces(card):
    """(English, printed) pairs of each face's name, type line and text."""
    if card.get("card_faces"):
        return [
            (
                (f.get("name", ""), f.get("type_line", ""), f.get("oracle_text", "")),
                (f.get("printed_name"), f.get("printed_type_line"), f.get("printed_text")),
            )
            for f in card["card_faces"]
        ]
    return [
        (
            (card.get("name", ""), card.get("type_line", ""), card.get("oracle_text", "")),
            (card.get("printed_name"), card.get("printed_type_line"), card.get("printed_text")),
        )
    ]


def subtypes_of(type_line, sep):
    """The subtypes of a type line ("Creature — Elf Druid"), split by `sep`."""
    for dash in (" — ", " ― ", "—"):
        if dash in type_line:
            return [s.strip() for s in type_line.split(dash, 1)[1].split(sep) if s.strip()]
    return []


def main(args):
    if len(args) != 1:
        raise SystemExit(__doc__)
    lang = args[0]
    known = known_oracle_ids()
    printings = []
    for query in (f"lang:{lang}", f"lang:{lang} t:token"):
        params = {"q": query, "unique": "cards", "order": "released", "dir": "desc"}
        if "token" in query:
            params["include_extras"] = "true"
        printings.extend(search(params))
        time.sleep(0.2)
    names, type_lines, text, images = {}, {}, {}, {}
    subtype_votes = defaultdict(Counter)
    paired = mismatched = 0
    for card in printings:
        if card.get("oracle_id") not in known and not any(
            f.get("oracle_id") in known for f in card.get("card_faces") or []
        ):
            continue
        if card.get("oracle_id") and card.get("image_uris", card.get("card_faces")):
            images.setdefault(card["oracle_id"], card["id"])
        face_pairs = faces(card)
        printed_names = []
        for (en_name, en_type, en_text), (name, type_line, printed) in face_pairs:
            if name:
                names.setdefault(en_name, name)
                printed_names.append(name)
            if type_line and en_type:
                type_lines.setdefault(en_type, type_line)
                en_subs = subtypes_of(en_type, " ")
                subs = subtypes_of(type_line, "・") if lang in ("ja", "zhs", "zht") else subtypes_of(type_line, " ")
                if en_subs and len(en_subs) == len(subs):
                    for e, t in zip(en_subs, subs):
                        subtype_votes[e][t] += 1
            if printed and en_text:
                en_paras = en_text.split("\n")
                paras = printed.split("\n")
                if len(en_paras) == len(paras):
                    paired += 1
                    for e, t in zip(en_paras, paras):
                        text.setdefault(e, t)
                else:
                    mismatched += 1
        if len(face_pairs) > 1 and len(printed_names) == len(face_pairs):
            names.setdefault(card["name"], " // ".join(printed_names))
    subtypes = {e: votes.most_common(1)[0][0] for e, votes in sorted(subtype_votes.items())}
    os.makedirs(OUT_DIR, exist_ok=True)
    out = {
        "names": dict(sorted(names.items())),
        "type_lines": dict(sorted(type_lines.items())),
        "text": dict(sorted(text.items())),
        "subtypes": subtypes,
        "images": dict(sorted(images.items())),
    }
    path = os.path.join(OUT_DIR, f"{lang}.json")
    with open(path, "w") as fh:
        json.dump(out, fh, ensure_ascii=False, indent=0, sort_keys=True)
        fh.write("\n")
    print(
        f"{path}: {len(names)} names, {len(type_lines)} type lines, {len(text)} paragraphs, "
        f"{len(subtypes)} subtypes, {len(images)} images; text paired for {paired} faces, {mismatched} skipped "
        f"(paragraphs don't line up)"
    )


if __name__ == "__main__":
    main(sys.argv[1:])
