#!/usr/bin/env python3
"""Fetch card data from Scryfall into data/sets/<set>.json, one file per set,
and token data into data/tokens/<set>.json.
Each entry is a printing: the same card (oracle id) appears in every set that
prints it, so a set's file lists all of its cards, reprints included. Rules
definitions are separate and exist once per oracle id, one file per card in
the card store (crates/cards/sets/<home set>/src/defs/<name>.rs).

    python3 scripts/fetch_cards.py --set fdn                   # a whole set
    python3 scripts/fetch_cards.py "Lightning Bolt" "Steam Vents"  # single cards
    python3 scripts/fetch_cards.py --tokens fdn                # a set's tokens
    python3 scripts/fetch_cards.py --index                     # data/index.json
    python3 scripts/fetch_cards.py --refresh                   # every file, from bulk data

--set fetches every card of that set (one entry per distinct oracle card,
in collector-number order). Re-running it refreshes the set's file.

--tokens fetches the Scryfall token set of card set <set> (the token set
whose parent is <set>, e.g. tfdn for fdn: its tokens, emblems and helper
cards, every printing) into data/tokens/<set>.json, with the same fields;
each entry's `set` is the token set's code. A double-faced token is one
entry per face (each face is its own token with its own oracle id), with
`face` 0 or 1. Tokens get identities (cards::token_ids) and printings
(cards::token_printings) from crates/cards/data/build.rs; they're never a card set.

Named cards are added to the set of their first printing (Scryfall's
earliest paper release). Re-running a name refreshes its entry.

--index downloads Scryfall's bulk data once (every printing, "Default
Cards") and writes data/index.json, the set index the progress report
(`cargo run --example coverage -- --html`) measures against: every set
Scryfall has (code, name, release date, set_type), and for the sets in
scope (set_type core, expansion, masters or draft_innovation, not
digital-only) the cards each prints: one entry per card (oracle id), as in
--set, with its collector number, name, layout, and why it isn't one the engine
takes on (`left_out`), if so. Other sets are listed as out of scope, without cards. It
never touches data/sets/.

--refresh rewrites every file in data/sets/ and data/tokens/ from the same
bulk data (one download instead of a search per set): each entry from its
own printing, so errata come in; a whole set's file also gains the cards it
lacks, a token file its token set's new printings. Run it, then --index
(which reuses the download, kept in target/ for the day), when Wizards
issues errata.

Only the fields the engine cares about are kept (`oracle_id` is the identity
the engine uses; `id` is the printing fetched, used for images), plus `set`
and `set_name`. Add --dry-run to print what would change without writing.
The next cargo build regenerates cards::ids and the set manifests from the data
(crates/cards/data/build.rs; no shard of the card store rebuilds), and the
wasm build embeds the new data. The set index also gives each card its home
set, the shard of the card store its file goes in.

Scryfall asks for a descriptive User-Agent and at most ~10 requests/second;
we sleep between requests to be polite.
"""
import gzip
import json
import os
import re
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
import uuid

DIR = "data/sets"
TOKEN_DIR = "data/tokens"
API = "https://api.scryfall.com/cards/search?"
HEADERS = {"User-Agent": "card-data-fetch/1.0", "Accept": "application/json"}
KEEP = [
    "oracle_id", "id", "lang", "name", "printed_name", "flavor_name", "collector_number", "mana_cost", "cmc", "type_line", "oracle_text",
    "power", "toughness", "loyalty", "defense", "colors", "color_identity",
    "keywords", "rarity", "layout", "card_faces", "produced_mana",
]


def fetch(url):
    """A Scryfall JSON response; a 429 (too many requests) waits and retries,
    longer each time."""
    for attempt in range(6):
        req = urllib.request.Request(url, headers=HEADERS)
        try:
            with urllib.request.urlopen(req, timeout=30) as resp:
                return json.load(resp)
        except urllib.error.HTTPError as e:
            if e.code != 429 or attempt == 5:
                raise
            time.sleep(2 ** attempt * 5)


def search(params):
    """Every card of a Scryfall search, following pagination."""
    url = API + urllib.parse.urlencode(params)
    cards = []
    while url:
        page = fetch(url)
        cards.extend(page["data"])
        url = page.get("next_page")
        if url:
            time.sleep(0.2)
    return cards


def plays(card):
    """Whether a card is one the engine could play: not a plane, a scheme, a sticker sheet, an acorn or silver-bordered
    card, a playtest card, or one about stickers, tickets or Attractions, which some sets print among the others."""
    texts = [f.get("oracle_text", "") + f.get("type_line", "") for f in [card, *card.get("card_faces", [])]]
    return (not any(re.search(r"\bsticker|\{TK\}|\bAttractions?\b", t) for t in texts)
            and card.get("layout") not in {"planar", "scheme", "vanguard"}
            and card.get("security_stamp") not in {"acorn", "heart"}
            and card.get("border_color") != "silver"
            and "playtest" not in (card.get("promo_types") or [])
            and (card.get("type_line") or "").split(" ")[0] not in {"Stickers", "Card", "Token"})


def slim(card):
    if card.get("layout") == "reversible_card":
        # One card printed on both sides (Scryfall gives the oracle id on
        # each face): the card its front is.
        front = card["card_faces"][0]
        card = {**card, "layout": "normal", **{k: front[k] for k in KEEP if k in front}}
        del card["card_faces"]
    out = {k: card[k] for k in KEEP if k in card}
    if "card_faces" in out:
        out["card_faces"] = [
            {k: f[k] for k in KEEP if k in f} for f in out["card_faces"]
        ]
    out["set"] = card["set"]
    out["set_name"] = card["set_name"]
    return out


def set_path(code):
    return os.path.join(DIR, f"{code}.json")


def load(path):
    return json.load(open(path)) if os.path.exists(path) else []


def collector_order(c):
    number = c["collector_number"]
    return (int("".join(ch for ch in number if ch.isdigit()) or 0), number)


def write(path, entries, dry_run):
    if dry_run:
        print(f"[dry run] would write {len(entries)} cards to {path}", file=sys.stderr)
        return
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w") as f:
        json.dump(entries, f, indent=1, ensure_ascii=False)
        f.write("\n")
    print(f"wrote {len(entries)} cards to {path}", file=sys.stderr)


def fetch_set(code, dry_run):
    code = code.lower()
    path = set_path(code)
    cards = search({"q": f"set:{code}", "order": "set", "unique": "cards"})
    paper = [c for c in cards if "paper" in c.get("games", ["paper"])]
    entries = [e for e in map(slim, filter(plays, paper or cards)) if not e["type_line"].startswith("Token")]
    entries.sort(key=collector_order)
    write(path, entries, dry_run)


def token_set(code):
    """The code of card set `code`'s token set (Scryfall's `parent_set_code`):
    t<code> when there is one, else the only token set of that parent."""
    sets = fetch("https://api.scryfall.com/sets")["data"]
    found = sorted(s["code"] for s in sets if s.get("parent_set_code") == code and s["set_type"] == "token")
    if f"t{code}" in found:
        return f"t{code}"
    if len(found) != 1:
        raise SystemExit(f"Scryfall has no single token set for {code}: {found}")
    return found[0]


def token_entries(card):
    """A token printing as data entries: one, or one per face of a
    double-faced token (whose faces have their own oracle ids), or one per
    half of a "flip" pair of two different tokens printed on one card (the
    Roles: "Monster // Sorcerer"), which Scryfall gives one oracle id for
    the pair: each half gets its own, `flip_face_oracle_id`, and keeps the
    pair's as `pair_oracle_id`."""
    faces = card.get("card_faces", [])
    if card.get("layout") == "flip" and faces and "oracle_id" in card:
        out = []
        for i, face in enumerate(faces):
            entry = slim({**{k: v for k, v in card.items() if k != "card_faces"}, **face})
            entry["oracle_id"] = flip_face_oracle_id(card["oracle_id"], face["name"])
            entry["pair_oracle_id"] = card["oracle_id"]
            entry["face"] = i
            out.append(entry)
        return out
    if "oracle_id" in card:
        return [slim(card)]
    out = []
    for i, face in enumerate(faces):
        entry = slim({**{k: v for k, v in card.items() if k != "card_faces"}, **face})
        entry["face"] = i
        out.append(entry)
    return out


# The pair each Role was first printed in: the same Role is printed in others.
ROLE_PAIRS = {
    "Cursed": "0664dcc8-fa68-4802-936f-ecd2979ebf3c",
    "Monster": "ed95e696-3e4d-4b2b-9327-46fc2604652c",
    "Royal": "48b92b4d-ba82-4ea4-a48b-3d2813350260",
    "Sorcerer": "ed95e696-3e4d-4b2b-9327-46fc2604652c",
    "Virtuous": "0873438f-14c4-4427-b42e-9f531ce86e7d",
    "Wicked": "0664dcc8-fa68-4802-936f-ecd2979ebf3c",
    "Young Hero": "48b92b4d-ba82-4ea4-a48b-3d2813350260",
}


def flip_face_oracle_id(pair_oracle_id, face_name):
    """The identity of one half of a flip pair of tokens (Scryfall has none
    of its own): a UUID derived from the oracle id of the pair (a Role's first
    one, ROLE_PAIRS) and the half's name, so every fetch gives the same one."""
    return str(uuid.uuid5(uuid.UUID(ROLE_PAIRS.get(face_name, pair_oracle_id)), face_name))


def fetch_tokens(code, dry_run):
    code = code.lower()
    tokens = token_set(code)
    cards = search({"q": f"set:{tokens}", "order": "set", "unique": "prints"})
    entries = [e for card in cards for e in token_entries(card)]
    entries.sort(key=lambda c: (collector_order(c), c.get("face", 0)))
    write(os.path.join(TOKEN_DIR, f"{code}.json"), entries, dry_run)


def first_printing(name):
    prints = search({"q": f'!"{name}"', "unique": "prints", "order": "released", "dir": "asc"})
    # Skip digital-only and promo-only printings when a paper set exists.
    paper = [p for p in prints if not p.get("digital") and p.get("set_type") not in ("promo", "token", "memorabilia")]
    return (paper or prints)[0]


def fetch_named(names, dry_run):
    for name in names:
        card = first_printing(name)
        path = set_path(card["set"])
        entries = [e for e in load(path) if e["oracle_id"] != card["oracle_id"]]
        entries.append(slim(card))
        entries.sort(key=lambda c: c["name"])
        print(f"{card['name']} -> {path} ({card['set_name']})", file=sys.stderr)
        write(path, entries, dry_run)
        time.sleep(0.15)


IN_SCOPE_TYPES = ["core", "expansion", "masters", "draft_innovation"]
# Layouts of objects that aren't cards of the set (Scryfall's "extras").
NOT_CARDS = {"token", "double_faced_token", "emblem", "art_series", "planar", "scheme", "vanguard"}


def in_scope(s):
    return s["set_type"] in IN_SCOPE_TYPES and not s.get("digital")


BULK_CACHE = "target/default-cards"


def bulk_printings():
    """Every printing in Scryfall's Default Cards bulk data, streamed from
    one download, kept in target/ for the day (so `--refresh` then `--index`
    download it once)."""
    today = time.strftime("%Y-%m-%d")
    path = next((p for p in (BULK_CACHE + ".gz", BULK_CACHE) if os.path.exists(p)), None)
    if path is None or time.strftime("%Y-%m-%d", time.localtime(os.path.getmtime(path))) != today:
        bulk = fetch("https://api.scryfall.com/bulk-data")["data"]
        entry = next(b for b in bulk if b["type"] == "default_cards")
        url = entry.get("jsonl_download_uri") or entry["download_uri"]
        print(f"downloading {url}", file=sys.stderr)
        for old in (BULK_CACHE + ".gz", BULK_CACHE):
            if os.path.exists(old):
                os.remove(old)
        path = BULK_CACHE + (".gz" if url.endswith(".gz") else "")
        os.makedirs(os.path.dirname(path), exist_ok=True)
        req = urllib.request.Request(url, headers=HEADERS)
        with urllib.request.urlopen(req, timeout=300) as resp, open(path + ".part", "wb") as out:
            while chunk := resp.read(1 << 20):
                out.write(chunk)
        os.replace(path + ".part", path)
    with (gzip.open(path, "rt", encoding="utf-8") if path.endswith(".gz") else open(path, encoding="utf-8")) as stream:
        for line in stream:
            line = line.strip().rstrip(",")
            if line.startswith("{"):
                yield json.loads(line)


def is_token(card):
    """Whether it's a token, by its type line too: a double-faced one printed
    in a card set has its token faces in another layout."""
    return card.get("layout") in {"token", "double_faced_token"} or card.get("type_line", "").startswith("Token ")


def left_out(card):
    """The kind of card this printing says it is, if one that isn't for the
    games the engine plays, or None: a conspiracy (rule 315), or a card legal
    in no format with "playtest card" on it, an acorn stamp or a silver
    border. Another printing of it may not say so."""
    if card.get("type_line", "").startswith("Conspiracy"):
        return "conspiracies"
    if card["legalities"]["vintage"] != "not_legal":
        return None
    if "playtest" in card.get("promo_types", []):
        return "playtest cards"
    if card.get("security_stamp") == "acorn" or card.get("border_color") == "silver":
        return "acorn and silver-bordered cards"
    return None


def is_set_card(card):
    """Whether a printing is one of its set's cards, as a set search lists
    them (not a token, emblem, art card or variation)."""
    return card.get("layout") not in NOT_CARDS and not is_token(card) and not card.get("variation") and not card.get("oversized")


# A data/sets file this small holds single cards added by name, not its whole set.
PARTIAL_SET = 20


def refresh(dry_run):
    """Rewrite every data/sets and data/tokens file from one bulk download:
    each entry from its own printing (the same `id`), so Oracle errata,
    type line, cost and keyword changes come in; a whole set's file also
    gains the cards its set prints that it lacks (a set fetched before its
    release), a token file every printing of its token set it lacks. A file
    of single cards keeps just its cards. Prints what changed."""
    by_id, by_set = {}, {}
    for card in bulk_printings():
        by_id[card["id"]] = card
        by_set.setdefault(card["set"], []).append(card)
    for name in sorted(os.listdir(DIR)):
        path = os.path.join(DIR, name)
        old = load(path)
        code = name[:-len(".json")]
        entries = []
        for e in old:
            card = by_id.get(e["id"])
            if card is None:
                print(f"{path}: {e['name']} ({e['id']}) is gone from the bulk data; kept as it was", file=sys.stderr)
                entries.append(e)
            else:
                entries.append(slim(card))
        if len(old) >= PARTIAL_SET:
            have = {e["oracle_id"] for e in entries}
            new = {}
            for card in by_set.get(code, []):
                oid = card.get("oracle_id")
                if not oid or oid in have or not is_set_card(card) or not plays(card) or "paper" not in card.get("games", ["paper"]):
                    continue
                if oid not in new or collector_order(card) < collector_order(new[oid]):
                    new[oid] = card
            for card in new.values():
                print(f"{path}: new card {card['name']} ({card['collector_number']})", file=sys.stderr)
                entries.append(slim(card))
            entries.sort(key=collector_order)
        if entries != old:
            write(path, entries, dry_run)
    for name in sorted(os.listdir(TOKEN_DIR)):
        path = os.path.join(TOKEN_DIR, name)
        old = load(path)
        entries = []
        for e in old:
            card = by_id.get(e["id"])
            if card is None:
                print(f"{path}: {e['name']} ({e['id']}) is gone from the bulk data; kept as it was", file=sys.stderr)
                entries.append(e)
                continue
            faces = token_entries(card)
            entries.append(faces[e.get("face", 0)] if "face" in e else faces[0])
        have = {e["id"] for e in old}
        for tset in sorted({e["set"] for e in old}):
            for card in by_set.get(tset, []):
                if card["id"] not in have:
                    print(f"{path}: new token printing {card['name']} ({card['collector_number']})", file=sys.stderr)
                    entries.extend(token_entries(card))
        entries.sort(key=lambda c: (collector_order(c), c.get("face", 0)))
        if entries != old:
            write(path, entries, dry_run)


def fetch_index(dry_run):
    sets = fetch("https://api.scryfall.com/sets")["data"]
    scope = {s["code"]: s for s in sets if in_scope(s)}
    # set -> oracle id -> the printing that stands for it (lowest collector
    # number, as a `unique=cards` search per set gives one per card)
    chosen = {code: {} for code in scope}
    kinds = {}
    for card in bulk_printings():
        if kind := left_out(card):
            kinds.setdefault(card.get("oracle_id"), [kind])
        code = card["set"]
        if code not in scope or card.get("layout") in NOT_CARDS or is_token(card) or card.get("variation"):
            continue
        if card.get("oversized") or "paper" not in card.get("games", ["paper"]):
            continue
        oid = card.get("oracle_id") or (card.get("card_faces") or [{}])[0].get("oracle_id")
        if not oid:
            continue
        known = chosen[code].get(oid)
        if known is None or collector_order(card) < collector_order(known):
            chosen[code][oid] = card
    names = {}
    for cards in chosen.values():
        for oid, c in cards.items():
            names.setdefault(oid, (c["name"], c["layout"]))
    card_list = sorted(names.items(), key=lambda kv: (kv[1][0], kv[0]))
    number = {oid: i for i, (oid, _) in enumerate(card_list)}
    out_sets = []
    for s in sorted(sets, key=lambda s: (s.get("released_at") or "", s["code"]), reverse=True):
        entry = {
            "code": s["code"],
            "name": s["name"],
            "released": s.get("released_at"),
            "set_type": s["set_type"],
        }
        if s.get("digital"):
            entry["digital"] = True
        if s["code"] in scope:
            printed = sorted(chosen[s["code"]].values(), key=collector_order)
            if not printed:
                continue
            entry["cards"] = [[c["collector_number"], number[c.get("oracle_id") or c["card_faces"][0]["oracle_id"]]] for c in printed]
        out_sets.append(entry)
    path = "data/index.json"
    if dry_run:
        print(f"[dry run] would write {len(out_sets)} sets, {len(card_list)} cards to {path}", file=sys.stderr)
        return
    with open(path, "w") as f:
        # One set or card per line, for readable diffs.
        f.write('{\n"generated": %s,\n"in_scope": %s,\n"sets": [\n' % (
            json.dumps(time.strftime("%Y-%m-%d")), json.dumps(IN_SCOPE_TYPES)))
        f.write(",\n".join(json.dumps(e, ensure_ascii=False, separators=(",", ":")) for e in out_sets))
        f.write('\n],\n"cards": [\n')
        f.write(",\n".join(json.dumps([oid, n, layout, *kinds.get(oid, [])], ensure_ascii=False, separators=(",", ":"))
                            for oid, (n, layout) in card_list))
        f.write("\n]\n}\n")
    in_scope_sets = sum(1 for e in out_sets if "cards" in e)
    print(f"wrote {path}: {in_scope_sets} sets in scope ({len(card_list)} cards), {len(out_sets) - in_scope_sets} out of scope", file=sys.stderr)


def main(args):
    dry_run = "--dry-run" in args
    args = [a for a in args if a != "--dry-run"]
    if args[:1] == ["--set"]:
        if len(args) != 2:
            raise SystemExit(__doc__)
        fetch_set(args[1], dry_run)
    elif args == ["--index"]:
        fetch_index(dry_run)
    elif args == ["--refresh"]:
        refresh(dry_run)
    elif args[:1] == ["--tokens"]:
        if len(args) != 2:
            raise SystemExit(__doc__)
        fetch_tokens(args[1], dry_run)
    elif args and not any(a.startswith("--") for a in args):
        fetch_named(args, dry_run)
    else:
        raise SystemExit(__doc__)


if __name__ == "__main__":
    main(sys.argv[1:])
