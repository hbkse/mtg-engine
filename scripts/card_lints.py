#!/usr/bin/env python3
"""card_lints.py <export dir> [--oracle <oracle-cards.jsonl>] [--out <file.md>] [--json <file>]
                [--set <code> ...] [--check <id> ...] [--top <n>] [--selftest [--samples <n>]]

Ranks implemented cards by how likely their definition is wrong: compares each
card's `CardDefinition` (as `cargo run --example export_cards -- <dir>` writes
it, `defs/<oracle id>.json`) with its Oracle text and Scryfall keywords, and
reports what the text says that the definition doesn't (or the other way
round). A lint finding is a lead for an audit, not a verdict: the text is
matched with regular expressions, the definition by the shape of its JSON.

Inputs:
- `<export dir>`: `cargo run --example export_cards -- <dir>` (only its files
  are read: `defs/`, `index.json`, `sets/`).
- Scryfall's Oracle Cards bulk data, downloaded into `target/oracle-cards.jsonl`
  unless `--oracle` names a copy (the same file `coverage_gaps.py` uses).

How a card is read: the definition splits into *units*, one per ability that
carries its oracle text (`.with_text(..)`: triggered and activated abilities,
wherever they are, granted ones included) with that ability's subtree, plus the
*rest* (spell abilities, statics, keywords, costs to cast) against the text
left once the units' texts are taken out. Every check compares a unit's text
with that unit's subtree only, so a number or a target in one ability can't
hide a miss in another. Tokens a card creates are inlined in the export; they
count for numbers, colors and keywords (a "2/2 white Knight ... with vigilance"
is the token's), never for abilities.

The checks, each with an id, a severity (3 high, 2 medium, 1 low) and a reason
(the report's table lists them all):
- abilities: a "When/Whenever/At" or "[cost]: [effect]" paragraph no ability
  carries (`ability-missing`), an ability's text that the current Oracle text
  no longer has (`text-drift`: errata, or old wording);
- keywords: a Scryfall keyword the definition never names (`kw-missing`, only
  for keywords the store always writes as their own variant, measured on the
  store), a `Keyword` the text never says (`kw-extra`);
- activated abilities: the cost's mana, {T}, {Q}, sacrifice, discard, life and
  loyalty against `costs`; "activate only as a sorcery / once each turn / if"
  against the ability's flags;
- triggers: "enters", "dies", "attacks", "blocks", "cast", upkeep, end step,
  combat damage, opponent in the trigger clause against the trigger, and the
  trigger's event kind against the clause (`trig-*-extra`); "triggers only once
  each turn";
- targets: how many targets the text names ("two target", "up to three
  target", "any number of target") against the target specs, and "up to"
  against `optional`;
- numbers: a number the text states that the ability's definition never has,
  and an amount the definition has that the text never states;
- effects and durations (`*-missing`: the text says it, the effect doesn't;
  `*-extra`: the effect does it, the text doesn't say it): draw, damage, gain
  and lose life, destroy, counter, discard, sacrifice, create a token, +1/+1
  and -1/-1 counters, search, mill, reveal, look, scry, surveil, "may", "until end of turn",
  "until your next turn", "until end of combat", "each opponent";
- filters: a color, card type, subtype or controller (you / an opponent) a
  filter names that the ability's text never says, a color word the
  definition never names.
Checks that judge the definition by its text skip an ability whose text names
a keyword action or ability with a builder ("amass Zombies 2", "support 2"):
the builder writes what the text doesn't say.

A card's score is the sum of its findings' severities (each check counted at
most twice), and the report lists cards by score. Writes Markdown (default
`target/card-lints.md`) and the same findings as JSON (default: the Markdown
path with `.json`). `--set` limits the cards to those the named sets print;
`--check` to the named checks; `--top` sets how many cards the Markdown lists
(default 300; the JSON has every finding).

`--selftest` measures the checks instead: it plants one mistake of each kind
(drop an ability, change an amount, flip a cost, a target's "up to", a
filter's color, a trigger's event, ...) in `--samples` random definitions
(default 300) and prints how many of them get a new finding. Run it after
changing a check: a tweak that silences false positives shouldn't cost recall.
"""
import json
import re
import sys
from collections import Counter
from pathlib import Path

sys.dont_write_bytecode = True  # no scripts/__pycache__ from the import below
sys.path.insert(0, str(Path(__file__).resolve().parent))
from coverage_gaps import oracle_cards  # noqa: E402  (the shared bulk-data download)

# ---------------------------------------------------------------------------
# arguments

def arg(flag, default=None):
    return sys.argv[sys.argv.index(flag) + 1] if flag in sys.argv else default


def args_after(flag):
    """Every value after `flag` up to the next `--flag`."""
    if flag not in sys.argv:
        return []
    out = []
    for a in sys.argv[sys.argv.index(flag) + 1:]:
        if a.startswith("--"):
            break
        out.append(a)
    return out


# ---------------------------------------------------------------------------
# text

NUMBER_WORDS = {
    "two": 2, "three": 3, "four": 4, "five": 5, "six": 6, "seven": 7, "eight": 8, "nine": 9,
    "ten": 10, "eleven": 11, "twelve": 12, "thirteen": 13, "fourteen": 14, "fifteen": 15,
    "sixteen": 16, "seventeen": 17, "eighteen": 18, "nineteen": 19, "twenty": 20,
    "thirty": 30, "forty": 40, "fifty": 50, "hundred": 100,
}
COLORS = ["white", "blue", "black", "red", "green"]


def strip_reminder(t):
    return re.sub(r"\s*\([^()]*\)", "", t)


def card_text(card):
    """The card's Oracle text, every face, reminder text removed."""
    faces = card.get("card_faces") or [card]
    return "\n".join(strip_reminder(f.get("oracle_text", "")) for f in faces if f.get("oracle_text"))


def face_names(card):
    """The names the text may call the card by. A one-word name is left alone
    unless the card is legendary: "Exile" and "Regenerate" are rules words."""
    names = [card["name"]] + [f["name"] for f in card.get("card_faces", [])]
    legendary = "Legendary" in card.get("type_line", "")
    out = set()
    for n in names:
        for part in n.split(" // "):
            out.add(part)
            if legendary:
                out.add(part.split(",")[0])  # "Omnath" for "Omnath, Locus of Rage"
    return {n for n in out if n and (" " in n or legendary)}


def normalize(t, names):
    """Lower case, card names as `this`, so a name's words never read as rules words."""
    for n in sorted(names, key=len, reverse=True):
        t = t.replace(n, "this")
    return t.replace("−", "-").replace("’", "'").lower()


def unquoted(t):
    """The text outside quotation marks (a granted ability's text is its own)."""
    return re.sub(r'"[^"]*"', '""', t)


def text_numbers(t):
    """Cardinal numbers the text states (2 and up: 1 is "a", "an", "one" everywhere)."""
    nums = Counter()
    for m in re.finditer(r"((\{[a-z]\})\2+)", t):  # {e}{e}{e}: three
        nums[len(m.group(1)) // len(m.group(2))] += 1
    t = re.sub(r"one, two, or three|one or two|one or more", " ", t)
    t = t.replace("full party", " 4 ")
    t = re.sub(r"\{[^}]*\}", lambda m: " " + m.group(0)[1:-1] + " " if m.group(0)[1:-1].isdigit() else " ", t)
    for m in re.finditer(r"(?<![\w.])[+-]?(\d+)(?!\w|\.\d)", t):
        nums[int(m.group(1))] += 1
    for m in re.finditer(r"\b(twenty|thirty|forty|fifty|sixty|seventy|eighty|ninety)-(one|two|three|four|five|six|seven|eight|nine)\b", t):
        tens = {"twenty": 20, "thirty": 30, "forty": 40, "fifty": 50, "sixty": 60, "seventy": 70, "eighty": 80, "ninety": 90}
        nums[tens[m.group(1)] + {"one": 1, "two": 2, "three": 3, "four": 4, "five": 5, "six": 6, "seven": 7, "eight": 8,
                                  "nine": 9}[m.group(2)]] += 1
    t = re.sub(r"\b(twenty|thirty|forty|fifty|sixty|seventy|eighty|ninety)-\w+", " ", t)
    for w, n in NUMBER_WORDS.items():
        nums[n] += len(re.findall(rf"\b{w}\b", t))
    return {n for n, c in nums.items() if c and n >= 2}


# ---------------------------------------------------------------------------
# definitions

DEF_SKIP = {"mana_cost", "power", "toughness", "loyalty", "defense", "colors", "types", "subtypes",
            "supertypes", "printing", "name", "oracle_id", "text", "prototype"}


def is_definition(d):
    return isinstance(d, dict) and "abilities" in d and "is_token" in d


def is_ability_with_text(d):
    return isinstance(d, dict) and isinstance(d.get("text"), str) and d["text"] and "effect" in d


class Facts:
    """What a subtree says: the enum variants and keys it uses, its numbers,
    its target specs and its costs, with tokens' parts kept apart."""

    def __init__(self):
        self.names = Counter()      # dict keys and string leaves (variants)
        self.ints = Counter()       # every integer (absolute value)
        self.amount_ints = Counter()  # integers in amount positions
        self.targets = []           # target specs
        self.token_names = Counter()  # from created tokens' definitions
        self.token_ints = Counter()
        self.cost_names = Counter()  # names used in activation costs
        self.counts = Counter()     # numbers written as repetition (see `facts`)
        self.color_lists, self.type_lists, self.subtype_lists = [], [], []  # filter predicates
        self.not_type_lists = []    # card types under a `Not` ("nonland", "permanent")
        self.controllers = Counter()  # `Controller` predicates: You / Opponent


AMOUNT_KEYS = {"Fixed", "count", "n", "Generic", "PayLife", "PayEnergy", "Loyalty", "Mill", "amount",
               "power", "toughness", "Crew", "Saddle", "times", "max", "min", "Toxic", "Ward"}


def collect(node, f, token=False, key=None):
    if isinstance(node, dict):
        if is_definition(node) and node.get("is_token"):
            for k in ("power", "toughness"):
                if isinstance(node.get(k), int):
                    f.token_ints[abs(node[k])] += 1
            for c in node.get("colors", []):
                f.token_names[c] += 1
            for t in node.get("types", []) + node.get("subtypes", []):
                f.token_names[t] += 1
            for a in node.get("abilities", []):
                collect(a, f, True)
            return
        if "filter" in node and "optional" in node and "any_number" in node and "different_controller_from" in node \
                and not token:
            f.targets.append(node)
        for k, v in node.items():
            if k in ("text", "oracle_id", "printing", "name", "label"):
                continue
            if is_definition(node) and k in DEF_SKIP:
                continue
            if k == "costs" and not token:
                f.cost_names.update(facts(v).names)
                for n, c in facts(v).ints.items():
                    f.ints[n] += c
                continue
            (f.token_names if token else f.names)[k] += 1
            collect(v, f, token, k)
    elif isinstance(node, list):
        for v in node:
            collect(v, f, token, key)
    elif isinstance(node, bool) or node is None:
        if node is True and key and not token:
            f.names[key + "=true"] += 1
        return
    elif isinstance(node, int):
        if abs(node) >= 2 ** 31 - 1 or abs(node) == 999:  # u32::MAX, 999 and the like: "any number"
            return
        (f.token_ints if token else f.ints)[abs(node)] += 1
        if not token and key in AMOUNT_KEYS:
            f.amount_ints[abs(node)] += 1
    elif isinstance(node, str):
        (f.token_names if token else f.names)[node] += 1
        m = re.fullmatch(r"([+-]?\d+)/([+-]?\d+)", node)  # a counter kind: "-0/-2"
        if m:
            for x in m.groups():
                (f.token_ints if token else f.ints)[abs(int(x))] += 1


def facts(node):
    """The `Facts` of a subtree."""
    f = Facts()
    collect(node, f)
    # Numbers written as repetition: "two target creatures" (two specs),
    # "sacrifice three creatures" (three identical costs).
    f.counts[len(f.targets)] += 1

    def repeats(n):
        if isinstance(n, dict):
            for k, v in n.items():
                if k == "targets" and isinstance(v, list):
                    f.counts[len(v)] += 1  # a mode's or a reflexive trigger's own targets
                if isinstance(v, list) and v:
                    same = Counter(json.dumps(x, sort_keys=True) for x in v)
                    if max(same.values()) >= 2:
                        f.counts[max(same.values())] += 1
                repeats(v)
        elif isinstance(n, list):
            for v in n:
                repeats(v)
    repeats(node if not isinstance(node, list) else {"_": node})
    predicates(f, node)
    return f


def split_units(defn):
    """(units, rest): each unit is (kind, text, subtree) for an ability with
    text; `rest` is the definition with those subtrees taken out."""
    units = []

    def walk(node, key=None, in_token=False, parent=None):
        if isinstance(node, dict):
            if is_definition(node) and node.get("is_token"):
                in_token = True
            if is_ability_with_text(node) and not in_token:
                me = len(units)
                units.append(None)
                inner = {k: walk(v, k, in_token, me) for k, v in node.items()}
                units[me] = (key, node["text"], inner, parent)
                return None
            return {k: walk(v, k, in_token, parent) for k, v in node.items()}
        if isinstance(node, list):
            return [walk(v, key, in_token, parent) for v in node]
        return node

    rest = walk(defn)
    return units, rest


def definitions(defn):
    """The definition and every face or alternative it carries (not tokens)."""
    out = [defn]
    for k in ("double_faced", "flip", "split", "meld"):
        v = defn.get(k)
        if isinstance(v, dict):
            for vv in v.values():
                if is_definition(vv):
                    out.extend(definitions(vv))
    for k in ("inset_spell", "prepare_spell"):
        if is_definition(defn.get(k)):
            out.extend(definitions(defn[k]))
    return out


def top_abilities(defn):
    return [a for d in definitions(defn) for a in d.get("abilities", [])]


# ---------------------------------------------------------------------------
# checks

SEVERITY = {}
REASON = {}
HITS = Counter()


def check(cid, sev, reason):
    SEVERITY[cid] = sev
    REASON[cid] = reason


class Card:
    def __init__(self, oid, defn, sc):
        self.oid = oid
        self.defn = defn
        self.sc = sc
        self.name = sc["name"]
        self.names = face_names(sc)
        self.raw = card_text(sc)
        self.text = normalize(self.raw, self.names)
        self.findings = []
        self.keywords = [normalize(k, self.names) for k in sc.get("keywords", [])]
        tree = dict(defn, abilities=[]) if isinstance(defn.get("split"), dict) else defn
        units, rest = split_units(tree)
        self.units = []
        rest_text = self.text
        for kind, t, sub, parent in units:
            nt = normalize(strip_reminder(t), self.names).strip()
            if nt and nt in self.text and "\n" not in nt:
                # A modal ability's text is its first line; its modes (or a
                # die's results table) are the lines after it.
                after = self.text.split(nt, 1)[1].split("\n")
                modes = []
                for line in after[1:]:
                    if not re.match(r"^(•|\d+(—\d+)? \|)", line):
                        break
                    modes.append(line)
                if modes and after[0].strip() == "" and (nt.endswith("—") or re.search(r"\bchoose\b|\broll\b", nt)):
                    nt = nt + "\n" + "\n".join(modes)
            self.units.append(Unit(kind, nt, sub, self.keywords))
        # A keyword granted inside an ability ("becomes a 7/7 ... with ward
        # {3}") is its own unit; its numbers still count for the ability.
        for (kind, t, sub, parent), u in zip(units, self.units):
            if u.keyword and parent is not None:
                self.units[parent].facts.ints.update(u.facts.ints)
                self.units[parent].facts.counts.update(u.facts.counts)
        for u in sorted(self.units, key=lambda u: -len(u.text)):
            if not u.text:
                continue
            if u.keyword:  # only as a whole line or an item of a keyword line
                rest_text = re.sub(rf"(^|\n|, ){re.escape(u.text)}(?=$|\n|,)", r"\1", rest_text, count=1)
            elif u.text in rest_text:
                rest_text = rest_text.replace(u.text, "", 1)
        self.rest_text = rest_text
        self.rest = Unit("Rest", rest_text, rest, self.keywords)
        self.all = facts(tree)
        self.reminder_targets = bool(re.search(r"(?i)\([^)]*\btargets?\b[^)]*\)", "\n".join(
            f.get("oracle_text", "") for f in (sc.get("card_faces") or [sc]))))

    def flag(self, cid, detail):
        self.findings.append((cid, detail))


def keyword_line(text, keywords):
    """The text is a keyword line ("ward {2}", "prowess, prowess", "suspend
    4—{1}{r}", "for mirrodin!"): every comma-separated item starts with one of
    the card's Scryfall keywords and no sentence follows."""
    t = text.strip().rstrip(".")
    if not t or ". " in t or "\n" in t:
        return False
    if re.fullmatch(r"[a-z][a-z'-]*( [a-z][a-z'-]*){0,2}( (\{[^}]+\})+| \d+| x)?(—\S+)?", t):
        return True  # one keyword with no sentence ("persist", "ward {1}", granted ones too)
    return all(any(item.strip().startswith(k) for k in keywords) for item in t.split(", "))



class Unit:
    """An ability with its text, or the rest of the card with the rest of the text."""

    def __init__(self, kind, text, sub, keywords=()):
        self.kind = kind
        self.text = text
        self.sub = sub
        self.facts = facts(sub)
        self.trigger_clause = ""
        eff_sub = sub
        eff_text = text
        if kind == "Triggered" and isinstance(sub, dict):
            body = re.sub(r"^[^—\n]*? — ", "", text) if re.match(r"^[^—\n,]*? — (when|whenever|at)\b", text) else text
            m = re.match(r"^((?:when|whenever|at)\b[^,]*),(.*)$", body, re.S)
            if m:
                self.trigger_clause, eff_text = m.group(1), m.group(2)
            eff_sub = {k: v for k, v in sub.items() if k != "trigger"}
        elif kind == "Activated" and isinstance(sub, dict):
            u = unquoted(text)
            if ":" in u:
                eff_text = text[len(u.split(":", 1)[0]) + 1:] if not '"' in u.split(":", 1)[0] else text
            eff_sub = {k: v for k, v in sub.items() if k != "costs"}
        self.eff_text = unquoted(eff_text)
        self.eff_text_quoted = eff_text
        self.eff = facts(eff_sub) if eff_sub is not sub else self.facts
        # A keyword's builder wrote the text ("Ward {2}", "Extort"): trusted.
        self.keyword = kind != "Rest" and keyword_line(text, keywords)
        self.label = "rest of the card" if kind == "Rest" else f"\"{text[:70]}\""


def phrase_checks():
    """(id, severity, reason, text regex, name pattern, direction): the
    pattern is a regex one of the subtree's variant or key names must match.
    Direction "text": the ability's effect text says it, its effect never
    does; "def": its effect does it, its effect text doesn't say it. The
    effect text is the text after a trigger's condition or a cost's colon, quoted
    text removed; the effect is the subtree without the trigger and costs."""
    return [
        # durations
        ("dur-eot-missing", 1, "text says \"until end of turn\", the ability has no until-end-of-turn effect",
         r"until end of turn", r"^(UntilEndOfTurn|UntilEndOfCombat|until_end_of_turn=true|Pump|MayPlay|.*PowerToughness.*|"
         r"GainFlashback.*|.*ThisTurn.*|Delayed.*|DuringTurn|ForTurn|.*Turn)$", "text"),
        ("dur-eot-extra", 1, "the ability lasts until end of turn, its text doesn't say so",
         r"until end of turn|this turn|until end of combat|until your next turn|\bgets?\b|\bgains?\b|\bbecomes?\b|"
         r"\bhas\b|\bhave\b|\bget\b|regenerate|untap|prevent|\bnext\b|\bcan't\b|detain|crew|saddle|counter|enters with",
         r"^(UntilEndOfTurn|until_end_of_turn=true)$", "def"),
        ("dur-next-turn-missing", 2, "text says \"until your next turn\", the ability has no such duration",
         r"until your next turn", r"UntilYourNextTurn|NextTurn|Detain", "text"),
        ("dur-combat-missing", 2, "text says \"until end of combat\", the ability has no such duration",
         r"until end of combat", r"UntilEndOfCombat|EndOfCombat", "text"),
        ("dur-combat-extra", 2, "the ability lasts until end of combat, its text doesn't say so",
         r"until end of combat|this combat|firebending", r"^UntilEndOfCombat$", "def"),
        # optional
        ("may-extra", 2, "the ability has an optional effect, its text has no \"may\"",
         r"\bmay\b|up to|any number|choose|if you do|unless|would|instead", r"^Optional$", "def"),
        # players
        ("each-opponent-missing", 1, "text says \"each opponent\", the ability never names opponents",
         r"each opponent", r"Opponent", "text"),
        # effects
        ("draw-missing", 1, "text says draw, the ability draws no card",
         r"\bdraws? (a|an|one|two|three|four|five|x|that many|cards?|\w+ cards?)\b", r"Draw", "text"),
        ("draw-extra", 3, "the ability draws cards, its text doesn't say draw",
         r"\bdraw", r"^DrawCards$", "def"),
        ("damage-missing", 1, "text says \"deals N damage\", the ability deals none",
         r"\bdeals? (\d+|x|that much|damage equal) ", r"Damage", "text"),
        ("damage-extra", 3, "the ability deals damage, its text doesn't",
         r"damage|\bfights?\b", r"^DealDamage$", "def"),
        ("gain-life-missing", 1, "text says gain N life, the ability gains none",
         r"\bgains? (\d+|x|that much) life", r"Life", "text"),
        ("gain-life-extra", 3, "the ability gains life, its text doesn't",
         r"\bgain|lifelink|extort", r"^GainLife$", "def"),
        ("lose-life-missing", 1, "text says lose N life, the ability loses none",
         r"\bloses? (\d+|x|that much) life", r"Life|Drain", "text"),
        ("lose-life-extra", 3, "the ability makes a player lose life, its text doesn't",
         r"\blos(e|es|t)\b|\bpay\b|afflict|extort", r"^LoseLife$", "def"),
        ("destroy-missing", 1, "text says destroy, the ability destroys nothing",
         r"^destroy|[.:] destroy", r"Destroy", "text"),
        ("destroy-extra", 3, "the ability destroys, its text doesn't",
         r"\bdestroy|umbra armor|totem armor", r"^Destroy$", "def"),
        ("counterspell-missing", 1, "text says counter target spell, the ability counters nothing",
         r"(^|[.:] )counter target\b", r"Counter", "text"),
        ("discard-missing", 1, "text says discard, the ability has no discard",
         r"(^|[.:] |, then )discard|player discards|opponent discards", r"Discard|Graveyard", "text"),
        ("sacrifice-missing", 1, "text says sacrifice, the ability has no sacrifice",
         r"(^|[.:] )sacrifice|(player|opponent) sacrifices", r"Sacrific", "text"),
        ("token-missing", 1, "text says create a token, the ability creates none",
         r"(^|[.:] |, then )create (a|an|one|two|three|four|five|x|that many) ", r"Token", "text"),
        ("plus-counter-missing", 1, "text says +1/+1 counter, the ability has none",
         r"\+1/\+1 counter", r"PlusOnePlusOne|Counter", "text"),
        ("plus-counter-extra", 2, "the ability uses +1/+1 counters, its text doesn't",
         r"\+1/\+1 counter|\bcounters?\b|amass|earthbend|bolster|incubate|awaken|adapt|support|monstrosity|"
         r"evolve|outlast|reinforce|graft|modular|riot|training|backup|fabricate|endless|renown|unleash|"
         r"bloodthirst|tribute|scavenge|sunburst|explore|connive|mentor|devour|ravenous|offspring|"
         r"undying|dethrone|level up|exploit|squad|forage|saddle|exhaust|venture|role", r"^PlusOnePlusOne$", "def"),
        ("minus-counter-missing", 1, "text says -1/-1 counter, the ability has none",
         r"-1/-1 counter", r"MinusOneMinusOne|Counter", "text"),
        ("minus-counter-extra", 2, "the ability uses -1/-1 counters, its text doesn't",
         r"-1/-1 counter|\bcounters?\b|wither|infect|persist|toxic|afflict|blight", r"^MinusOneMinusOne$", "def"),
        ("search-missing", 1, "text says search your library, the ability searches nothing",
         r"\bsearch(es)? (your|their|its|that player's) library for", r"Search|Library", "text"),
        ("mill-missing", 2, "text says mill, the ability mills nothing",
         r"\bmills? (a|an|one|two|three|four|five|x|\d+|that many|\w+) cards?", r"Mill", "text"),
        ("reveal-missing", 2, "text says to reveal the top cards of a library, the ability shows them to nobody",
         r"\breveals? (the|that many|x|a number of)\b[^.]*\btop\b", r"Reveal|SeparatePiles|Clash|Explore", "text"),
        ("look-missing", 2, "text says to look at the top cards of a library, the ability shows them to nobody",
         r"\blooks? at (the|that many|x)\b[^.]*\btop\b(?!.*any time)",
         r"LookAt|LookWhile|ChooseCards|SeparatePiles|Scry|Surveil|Fateseal|AnyOrder|FaceDown|Manifest", "text"),
        ("scry-missing", 2, "text says scry, the ability doesn't scry",
         r"\bscry \d", r"Scry", "text"),
        ("surveil-missing", 2, "text says surveil, the ability doesn't surveil",
         r"\bsurveil \d", r"Surveil", "text"),
    ]


def trigger_checks():
    """(id, severity, reason, regex over the trigger clause, regex over the
    trigger's JSON (with its intervening-if condition), direction): "text"
    flags a clause that says it when the trigger doesn't; "def" a trigger
    that has it when the clause doesn't say it."""
    return [
        ("trig-enters", 2, "the trigger says \"enters\", the trigger has no entering event",
         r"^(when|whenever)\b.*\benters?\b", r'"Entered"|"To":"Battlefield"|Enter', "text"),
        ("trig-enters-extra", 3, "the trigger is an entering event, its clause doesn't say \"enters\"",
         r"\benters?\b|\bentered\b|battlefield|\bcreate|\bevolve|\balliance|\blandfall|\bconstellation|\bmorbid|\brally",
         r'^\[\{"(On|OneOrMore)":\{"kind":"Entered"', "def"),
        ("trig-dies", 2, "the trigger says \"dies\", the trigger isn't a death",
         r"\bdies\b|\bdie\b", r'"To":"Graveyard"|Died|Dies|Graveyard', "text"),
        ("trig-attacks", 2, "the trigger says \"attacks\", the trigger has no attack",
         r"\battacks?\b", r"Attack", "text"),
        ("trig-attacks-extra", 3, "the trigger is an attack, its clause doesn't say attack",
         r"\battack|\braid|\bbattalion|\bexert|\bmyriad|\bmelee|\bannihilator|\bbattle cry|\bpack tactics|\bmentor|"
         r"\bdethrone|\bsaddle|\bcombat", r'^\[\{"(On|OneOrMore)":\{"kind":"Attacked"', "def"),
        ("trig-blocks", 2, "the trigger says \"blocks\", the trigger has no block",
         r"\bblocks\b|\bbecomes blocked\b", r"Block", "text"),
        ("trig-upkeep", 2, "the trigger says upkeep, the trigger isn't the upkeep",
         r"\bupkeep\b", r"Upkeep", "text"),
        ("trig-end-step", 2, "the trigger says end step, the trigger isn't the end step",
         r"\bend step\b", r'"End"|EndStep', "text"),
        ("trig-cast", 2, "the trigger says cast, the trigger isn't a cast",
         r"\bcasts?\b", r"Cast|Copied", "text"),
        ("trig-cast-extra", 3, "the trigger is a spell cast, its clause doesn't say cast",
         r"\bcast|\bcop(y|ies)|\bexpend|\bplay|\bprowess|\bmagecraft|\bstorm|\bheroic|\bcascade|\bconspire|\breplicate|\bcasualty",
         r'^\[\{"(On|OneOrMore)":\{"kind":"SpellCast"', "def"),
        ("trig-combat-damage", 2, "the trigger says combat damage, the trigger isn't combat damage",
         r"combat damage", r"Combat", "text"),
        ("trig-your", 1, "the trigger is about your own turn or step, the trigger never says you",
         r"\byour (upkeep|end step|turn|draw step|precombat main|combat)\b", r'"You"|YourTurn|Controller', "text"),
        ("trig-opponent", 2, "the trigger is about an opponent, the trigger never says opponent",
         r"\bopponents?\b", r"Opponent|YourTurn", "text"),
    ]


def cost_parts(t):
    """The cost of an activated ability's text: before the first colon outside quotes."""
    u = unquoted(t)
    if ":" not in u:
        return None
    return u.split(":", 1)[0]


def mana_symbols(t):
    out = Counter()
    for s in re.findall(r"\{([^}]+)\}", t):
        out[s] += 1
    return out


COLOR_LETTERS = {"w": "White", "u": "Blue", "b": "Black", "r": "Red", "g": "Green", "c": "Colorless"}


def def_mana(costs):
    """Generic total and colored symbols of the `Mana` costs in a cost list."""
    generic, colored, other = 0, Counter(), 0
    def symbols(x):
        if isinstance(x, dict):
            if isinstance(x.get("symbols"), list):
                yield from x["symbols"]
            else:
                for v in x.values():
                    yield from symbols(v)
        elif isinstance(x, list):
            for v in x:
                yield from symbols(v)
    for c in costs:
        if isinstance(c, dict) and not any(k.startswith(("SacrificeOrPay", "ExileOrPay", "TapOrPay", "DiscardOrPay"))
                                           for k in c):
            for s in symbols(c):
                if isinstance(s, dict) and "Generic" in s:
                    generic += s["Generic"]
                elif isinstance(s, dict) and "Colored" in s:
                    colored[s["Colored"]] += 1
                else:
                    other += 1
    return generic, colored, other


def text_mana(cost):
    generic, colored, other = 0, Counter(), 0
    for s, n in mana_symbols(cost).items():
        if s.isdigit():
            generic += int(s) * n
        elif s in COLOR_LETTERS and s != "c":
            colored[COLOR_LETTERS[s]] += n
        elif s in ("t", "q", "e"):
            continue
        else:
            other += n
    return generic, colored, other


def run_checks(c, enabled):
    def on(cid):
        return enabled is None or cid in enabled

    sc, text = c.sc, c.text

    # --- keywords (Scryfall's list vs the definition)
    kws = sc.get("keywords", [])
    for k in kws:
        cid = "kw-missing"
        if not on(cid) or k not in RELIABLE_KW:
            continue
        variant = camel(k)
        if not uses_name(c.all, variant):
            c.flag(cid, f"Scryfall keyword {k!r} not found in the definition")
    if on("kw-extra"):
        kw_lower = {k.lower() for k in kws}
        for a in top_abilities(c.defn):
            if isinstance(a, dict) and "Keyword" in a and isinstance(a["Keyword"], str):
                k = a["Keyword"]
                words = re.sub(r"(?<!^)(?=[A-Z])", " ", k).lower()
                squash = re.sub(r"[^a-z]", "", words)
                if squash not in {re.sub(r"[^a-z]", "", x) for x in kw_lower} and squash not in re.sub(r"[^a-z]", "", text) \
                        and not (k == "Changeling" and "every creature type" in text):
                    c.flag("kw-extra", f"keyword {k} in the definition, not in the text or Scryfall's keywords")

    # --- units: every ability with text, then the rest
    base_on = on
    own_subtypes = {st for d in definitions(c.defn) for st in d.get("subtypes", [])}
    for u in c.units + [c.rest]:
        if u.keyword:
            continue
        kind, t, f, sub, label = u.kind, u.text, u.facts, u.sub, u.label
        tu = unquoted(t)
        # A keyword action or ability the text names ("amass Zombies 2",
        # "support 2", "earthbend 2") is a builder's work: its filters,
        # targets and amounts aren't in the text, so the checks that judge
        # the definition by the text ("extra") skip the unit.
        builder = any(re.search(rf"\b{re.escape(normalize(k, c.names))}", tu) for k in sc.get("keywords", [])
                      if k.lower() not in EVERGREEN)
        if kind == "Rest":  # a keyword's text is a unit, the rest of what its builder wrote stays here
            builder = builder or any(x.keyword and not x.text.split(" ")[0] in EVERGREEN for x in c.units)

        def on(cid, _builder=builder):
            return base_on(cid) and not (_builder and cid in BUILDER_SKIPS)
        # numbers
        comparative = re.search(r"or (fewer|more|greater|less)|less than|more than|greater than|fewer than", t)
        if on("num-missing"):
            nums = text_numbers(unquoted(t))
            have = f.ints | f.token_ints | f.counts
            if any(re.search(r"Double|Twice|Piles|Pair|Second", n) for n in f.names):
                have[2] += 1  # "draw two cards instead" is doubling, "two piles" a separation
            missing = sorted(n for n in nums if not have[n]
                             and not (comparative and (have[n - 1] or have[n + 1])))
            if missing:
                c.flag("num-missing", f"{label}: text says {', '.join(map(str, missing))}, the definition never has it")
        if on("num-extra") and "Class" not in sc.get("type_line", ""):
            nums = text_numbers(t)
            extra = sorted(n for n in f.amount_ints if n >= 2 and n not in nums
                           and not (comparative and (n - 1 in nums or n + 1 in nums)))
            if extra:
                c.flag("num-extra", f"{label}: the definition has {', '.join(map(str, extra))}, the text never says it")
        # targets
        if on("target-count") or on("target-optional"):
            tc, up_to, any_n = target_words(tu)
            tc_full, up_full, any_full = target_words(t)
            specs = f.targets
            n_specs, unbounded = 0, False
            for sp in specs:
                mc = sp.get("max_count")
                if sp.get("any_number") and isinstance(mc, dict) and isinstance(mc.get("Fixed"), int):
                    n_specs += mc["Fixed"]
                elif sp.get("any_number"):
                    n_specs += 1
                    unbounded = True
                else:
                    n_specs += 1
            shared = tc and "\n•" in t and n_specs % tc == 0 and re.search(r"choose (one|two)", t)
            if on("target-count") and tc != n_specs and tc_full != n_specs and not shared \
                    and not ((any_n or any_full or unbounded) and n_specs >= 1 and max(tc, tc_full) >= 1) \
                    and not (c.reminder_targets and n_specs > tc):
                c.flag("target-count", f"{label}: text names {tc} target(s), the definition has {n_specs} target spec(s)")
            if on("target-optional"):
                opt = sum(1 for s in specs if s.get("optional") and not s.get("any_number"))
                if up_to and not opt and not any(s.get("any_number") for s in specs) and n_specs:
                    c.flag("target-optional", f"{label}: text says \"up to ... target\", no target spec is optional")
                if opt and not up_to and not re.search(r"\bup to\b|any number|you may|if (it was )?kicked|\bmay\b|one or (two|more)", tu):
                    c.flag("target-optional", f"{label}: a target spec is optional, the text has no \"up to\"")
        # phrases
        for cid, sev, reason, rx, names, direction in PHRASES:
            if not on(cid):
                continue
            # the text direction reads the effect without quotes and looks in
            # the costs too ("{T}, Mill a card: Add {C}" in the rest); the
            # definition direction reads quoted abilities too.
            said = re.search(rx, u.eff_text if direction == "text" else u.eff_text_quoted, re.M)
            done = any(re.search(names, n) for n in u.eff.names) or \
                direction == "text" and any(re.search(names, n) for n in u.facts.cost_names)
            if direction == "text" and said and not done:
                c.flag(cid, f"{label}")
            elif direction == "def" and done and not said:
                c.flag(cid, f"{label}")
        # colors and card types in filters: a list of one or two ("white or
        # blue", "artifact or creature"); longer lists spell out "colored",
        # "permanent", "nonland" and the like.
        if on("color-extra") or on("color-missing"):
            colors_said = {col for col in COLORS if re.search(rf"\b(non-?)?{col}\b", t)}
            if on("color-extra") and not re.search(r"\bcolou?rs?\b|colored|multicolored|monocolored", t):
                for lst in f.color_lists:
                    if len(lst) <= 2 and not any(x.lower() in colors_said for x in lst):
                        c.flag("color-extra", f"{label}: a filter names {' or '.join(lst)}, the text never says it")
            if on("color-missing"):
                for col in sorted(colors_said):
                    variant = col.capitalize()
                    if not (f.names[variant] or f.token_names[variant] or f.cost_names[variant]):
                        c.flag("color-missing", f"{label}: text says {col}, the definition never names {variant}")
        if on("type-extra") and not re.search(r"card types?|permanent types?|\bhistoric\b", t):
            # "nonX" spelled for "permanent", "spell", "nonland": a negated list
            # only counts when the text names no such thing
            negated = [] if re.search(r"permanent|spell|\bnon", t) else f.not_type_lists
            for lst in f.type_lists + negated:
                if len(lst) > 2:
                    continue
                words = [w.lower() for w in lst]
                if "kindred" in words:
                    words.append("tribal")
                if "land" in words:
                    words += ["plains", "island", "swamp", "mountain", "forest", "desert", "gate", "cave", "town", "sphere"]
                if "creature" in words:
                    words += ["attacking", "blocking", "power", "toughness", "dies", "die"]
                # a subtype the text names implies its card type ("Aura spell", "Elves")
                if any(any(says_subtype(st, t) for st in sl) for sl in f.subtype_lists):
                    continue
                if not any(re.search(rf"{w}", t) for w in words):
                    c.flag("type-extra", f"{label}: a filter names {' or '.join(lst)}, the text never says it")
        if on("subtype-extra"):
            for lst in f.subtype_lists:
                if len(lst) > 2 or not lst:
                    continue
                if any(st in own_subtypes for st in lst) or "Saga" in lst and "historic" in t \
                        or "Aura" in lst and re.search(r"enchant", t):
                    continue
                if not any(says_subtype(st, t) for st in lst) and not re.search(r"basic land type|creature type|chosen type", t):
                    c.flag("subtype-extra", f"{label}: a filter names {' or '.join(lst)}, the text never says it")
        # controller predicates
        if on("controller-extra"):
            if u.eff.controllers["Opponent"] and not re.search(
                    r"opponent|don't control|do not control|you don't|defending player|that player|its controller|"
                    r"their|enchanted player", t):
                c.flag("controller-extra", f"{label}: a filter says an opponent controls it, the text doesn't")
            if u.eff.controllers["You"] and not re.search(r"\byou\b|\byour\b|\bthis\b|\bown|\bmine\b", t):
                c.flag("controller-extra", f"{label}: a filter says you control it, the text doesn't")

        if kind == "Triggered":
            trig = sub.get("trigger") if isinstance(sub, dict) else None
            clause = u.trigger_clause
            tf = facts([[x.sub.get("trigger"), x.sub.get("condition")] for x in c.units
                        if x.text == u.text and x.kind == "Triggered" and isinstance(x.sub, dict)])
            same = [x.sub for x in c.units if x.text == u.text and x.kind == "Triggered" and isinstance(x.sub, dict)]
            tj_text = json.dumps([[x.get("trigger"), x.get("condition")] for x in same], separators=(",", ":"))
            tj_def = json.dumps([x.get("trigger") for x in same], separators=(",", ":"))
            for cid, sev, reason, rx, jrx, direction in TRIGGERS:
                if not on(cid) or "Chapter" in tf.names or not clause:
                    continue
                sentence = re.split(r"\.( |$)", re.sub(r"^[^—\n]*? — ", "", t))[0]
                said = re.search(rx, clause) or direction == "def" and re.search(rx, sentence)
                has = re.search(jrx, tj_text if direction == "text" else tj_def)
                if direction == "text" and said and not has or direction == "def" and has and not said:
                    c.flag(cid, f"{label}: trigger {short(trig)}")
            if on("trig-kind") and not t.startswith("to solve") and not any(t.startswith(k.lower()) for k in sc.get("keywords", [])) and not re.match(r"^(.* — )?(when|whenever|at|i|ii|iii|iv|v|vi)\b", t) and "Chapter" not in tf.names:
                c.flag("trig-kind", f"{label}: a triggered ability whose text isn't \"when/whenever/at\"")
            if on("once-each-turn") and ("only once each turn" in t and not sub.get("once_per_turn")
                                          or sub.get("once_per_turn") and not re.search(r"once each turn|first time each turn", t)) \
                    and not sub.get("do_only_once_each_turn"):
                c.flag("once-each-turn", f"{label}: \"triggers only once each turn\" and once_per_turn disagree")
        if kind == "Activated":
            cost = cost_parts(t)
            costs = sub.get("costs", [])
            cf = facts(costs)
            keyworded = re.match(r"^([a-z' ]+) — ", t) and any(t.startswith(k) for k in c.keywords)
            if cost is None:
                if on("act-kind") and not re.match(r"^(equip|cycling|\w+cycling|crew|saddle|station|ninjutsu|level up|reinforce|transmute|outlast|scavenge|unearth|embalm|eternalize|boast|forecast|channel|transfigure|fortify|reconfigure|craft|exhaust|encore|morph|megamorph|disguise|bloodrush|adapt|monstrosity|auraswap|splice|evoke|dash|blitz|plot|prowl)", t):
                    c.flag("act-kind", f"{label}: an activated ability whose text has no cost colon")
                continue
            if on("cost-mana"):
                tg, tc_, to = text_mana(cost)
                dg, dc, do = def_mana(costs)
                if (tg, tc_) != (dg, dc) and not sub.get("costs_less") and not re.search(r"\{x\}", cost) \
                        and not cf.names["Loyalty"]:
                    c.flag("cost-mana", f"{label}: cost says {cost.strip()!r}, the definition pays generic {dg} {dict(dc)}")
            if on("cost-tap") and ("{t}" in cost) != bool(cf.names["Tap"]):
                c.flag("cost-tap", f"{label}: {{T}} in the cost and the definition's Tap cost disagree")
            if on("cost-untap") and ("{q}" in cost) != bool(cf.names["Untap"]):
                c.flag("cost-untap", f"{label}: {{Q}} in the cost and the definition's Untap cost disagree")
            if on("cost-sacrifice") and bool(re.search(r"\bsacrifice", cost)) != any("Sacrifice" in n for n in cf.names):
                c.flag("cost-sacrifice", f"{label}: sacrifice in the cost and the definition's costs disagree")
            if on("cost-discard") and bool(re.search(r"\bdiscard", cost)) != any("Discard" in n for n in cf.names):
                c.flag("cost-discard", f"{label}: discard in the cost and the definition's costs disagree")
            if on("cost-life"):
                m = re.search(r"pay [^,]*\blife\b", cost)
                pays = any("Life" in n for n in cf.names)
                if m and not pays:
                    c.flag("cost-life", f"{label}: the cost pays life, the definition doesn't")
                elif not m and pays:
                    c.flag("cost-life", f"{label}: the definition pays life, the cost doesn't")
            if on("cost-loyalty"):
                m = re.match(r"^\s*([+-])\s*(\d+|x)\s*$", cost)
                loy = [x["Loyalty"] for x in costs if isinstance(x, dict) and "Loyalty" in x]
                if m and m.group(2) != "x":
                    n = int(m.group(2)) * (1 if m.group(1) == "+" else -1)
                    if loy != [n]:
                        c.flag("cost-loyalty", f"{label}: loyalty cost {n}, the definition has {loy}")
                elif re.match(r"^\s*0\s*$", cost) and loy != [0]:
                    c.flag("cost-loyalty", f"{label}: loyalty cost 0, the definition has {loy}")
            if on("act-sorcery") and ("activate only as a sorcery" in t) and not sub.get("sorcery_speed"):
                c.flag("act-sorcery", f"{label}: \"activate only as a sorcery\" but not sorcery speed")
            if on("act-sorcery") and not keyworded and sub.get("sorcery_speed") and not any("Loyalty" in n for n in cf.names) and \
                    not re.search(r"as a sorcery|activate only|only any time you could cast a sorcery", t) and \
                    not re.search(r"^(\{[^}]+\})+: level \d", t) and \
                    not re.match(r"^[+-]?(\d+|x):", t) and \
                    not re.match(r"^(equip|fortify|reconfigure|level up|outlast|scavenge|embalm|eternalize|craft|station|adapt|unearth|encore|auraswap|monstrosity)", t):
                c.flag("act-sorcery", f"{label}: sorcery speed, the text doesn't say \"as a sorcery\"")
            if on("act-once") and not keyworded and bool(re.search(r"activate only .*once each turn", t)) != bool(sub.get("once_per_turn")):
                c.flag("act-once", f"{label}: \"activate only once each turn\" and once_per_turn disagree")
            if on("act-condition") and re.search(r"activate only (if|during|while|when|before)", t) and not sub.get("condition") \
                    and not (re.search(r"activate only (if|while) this card is (in your graveyard|exiled)", t)
                             and (sub.get("from_graveyard") or sub.get("from_exile"))):
                c.flag("act-condition", f"{label}: \"activate only if/during ...\" with no condition")

    on = base_on

    # --- an ability's text the current Oracle text doesn't have (errata, or
    # written from another printing's wording)
    if on("text-drift"):
        def flat(x):  # reminder text kept: keywords' granted abilities are written there
            return re.sub(r"\s+", " ", re.sub(r"[.—]", " ", re.sub(r"[\"'()\[\]]", "", x))).strip()
        raw = "\n".join(f.get("oracle_text", "") for f in (sc.get("card_faces") or [sc]))
        full = flat(normalize(raw, c.names)) + "\n" + flat(normalize(strip_reminder(raw), c.names))
        for u in c.units:
            if u.text and not u.keyword and flat(u.text.split("\n")[0]) not in full:
                c.flag("text-drift", f"{u.label}: not in the current Oracle text")

    # --- abilities with no unit
    if on("ability-missing"):
        spell = not any(t in ("Creature", "Artifact", "Enchantment", "Land", "Planeswalker", "Battle")
                        for d in definitions(c.defn) for t in d.get("types", []))
        # Abilities with no text (mana abilities, and a few others) may be
        # what an unmatched activated paragraph is.
        textless = sum(1 for a in top_abilities(c.defn) if isinstance(a, dict) and isinstance(a.get("Activated"), dict)
                       and not a["Activated"].get("text"))
        for para in c.text.split("\n"):
            p = unquoted(para).strip()
            body = re.sub(r"^[^—]*? — ", "", p) if " — " in p else p
            trig = re.match(r"^(when|whenever|at the beginning|at end of)\b", body)
            act = (":" in p) and not re.search(r"\badds?\b", p.split(":", 1)[1][:80]) and \
                not re.match(r"^(choose|•)", p)
            if not (trig or act) or "teammate" in p:
                continue
            if trig and (spell or re.match(r"^[^,]*\bthis turn\b", body) or re.match(r"^when you next\b", body)) \
                    and not re.match(r"^when you cast this spell", body):
                continue  # a delayed trigger the spell or ability creates
            if not any(u.text and (u.text in para or para.strip() in u.text) for u in c.units):
                if act and not trig and textless:
                    textless -= 1
                    continue
                kind = "triggered" if trig else "activated"
                c.flag("ability-missing", f"{kind} ability \"{para.strip()[:80]}\" has no ability with its text")


def says_subtype(st, t):
    """The text names the subtype, singular or plural ("elf" / "elves")."""
    w = st.lower()
    forms = {w}
    if w.endswith("fe"):
        forms.add(w[:-2] + "ves")
    elif w.endswith("f"):
        forms.add(w[:-1] + "ves")
    elif w.endswith("y"):
        forms.add(w[:-1] + "ies")
    if w.endswith("man"):
        forms.add(w[:-3] + "men")
    return any(re.search(rf"\b{re.escape(x)}", t) for x in forms)


KEYWORD_ALIASES = {"Investigate": "Clue", "Amass": "Army", "Incubate": "Incubator", "Treasure": "Treasure",
                   "Food": "Food", "Blood": "Blood", "Map": "Map"}


def uses_name(f, variant):
    """The subtree uses a variant or key named after the keyword, in any case
    (`Kicker`, `KickerCost`, `CantTransform`, a "deathtouch" counter), or the
    token a keyword action makes (investigate: a Clue)."""
    want = {variant.lower(), KEYWORD_ALIASES.get(variant, variant).lower()}
    words = [w[:5].lower() for w in re.findall(r"[A-Z][a-z]*", variant)]
    for bag in (f.names, f.token_names, f.cost_names):
        for n in bag:
            low = n.lower()
            if any(w in low for w in want) or words and all(w in low for w in words) and len("".join(words)) >= 5:
                return True
    return False


def short(x, n=90):
    s = json.dumps(x, separators=(",", ":"))
    return s if len(s) <= n else s[:n] + "…"


def camel(k):
    return "".join(w[:1].upper() + w[1:] for w in re.split(r"[\s\-]+", k.replace("'", "")))


def target_words(t):
    """(count, up_to, any_number) of the word "target" as a noun in the text:
    "target creature" 1, "two target creatures" 2, "up to three targets" 3,
    "any number of target(s)" any."""
    count, up_to, any_n = 0, False, False
    for m in re.finditer(r"\btargets?\b", t):
        before = t[max(0, m.start() - 40):m.start()]
        after = t[m.end():m.end() + 6]
        plural = m.group(0) == "targets"
        if re.search(r"\b(the|new|its|single|same|as|that|this|chosen|each|their|his|her|any of the|could|can|can't|cannot|would|may|must|might|doesn't|does|didn't|don't)\s+$", before):
            continue
        if after.startswith(" of") and not re.search(r"\bany\s+$", before):
            continue
        if re.search(r"'s\s+$", before):  # "this spell's target"
            continue
        n = None
        mm = re.search(r"(up to |one or |one, two, or )?(\w+)\s+(other\s+|another\s+|different\s+)?$", before)
        if mm:
            w = mm.group(2)
            if w in NUMBER_WORDS:
                n = NUMBER_WORDS[w]
            elif w == "one":
                n = 1
            elif w == "x":
                n, any_n = 1, True
            if mm.group(1) == "up to ":
                up_to = True
        if re.search(r"any number of\s+(other\s+)?$|that many\s+$", before):
            n, any_n = 1, True
        if plural and n is None:
            continue  # "it targets", "choose new targets"
        sentence = re.split(r"[.\n]", before)[-1]
        if re.search(r"for each player\b", sentence):
            n = (n or 1) * 2  # two players
        elif re.search(r"for each colou?r\b", sentence):
            n = (n or 1) * 5
        count += n or 1
    return count, up_to, any_n


def predicates(f, node, negated=False):
    """Predicates in filters: colors, card types, subtypes, controllers (not
    in costs, which the cost checks read, nor in abilities a player gets,
    whose "you" is that player)."""
    if isinstance(node, dict):
        if is_definition(node) and node.get("is_token"):
            return
        for k, v in node.items():
            if k in ("costs", "PlayerGetsAbility"):
                continue
            if k == "Color" and isinstance(v, list):
                f.color_lists.append([x for x in v if isinstance(x, str)])
            elif k == "Type" and isinstance(v, list):
                (f.not_type_lists if negated else f.type_lists).append([x for x in v if isinstance(x, str)])
            elif k == "Subtype" and isinstance(v, list):
                f.subtype_lists.append([x for x in v if isinstance(x, str)])
            elif k == "Controller" and isinstance(v, str):
                f.controllers[v] += 1
            predicates(f, v, negated=negated or k == "Not")
    elif isinstance(node, list):
        for v in node:
            predicates(f, v, negated=negated)


PHRASES = phrase_checks()
TRIGGERS = trigger_checks()
RELIABLE_KW = set()  # see `calibrate`
# Keywords that build no filters, targets or amounts of their own.
EVERGREEN = {"flying", "first strike", "double strike", "deathtouch", "haste", "hexproof", "indestructible",
             "lifelink", "menace", "reach", "trample", "vigilance", "defender", "flash", "shroud", "fear",
             "intimidate", "changeling", "islandwalk", "swampwalk", "mountainwalk", "forestwalk", "plainswalk",
             "landwalk", "protection", "enchant"}
BUILDER_SKIPS = {"num-extra", "target-optional", "color-extra", "type-extra", "subtype-extra", "controller-extra",
                 "dur-eot-extra", "dur-combat-extra", "may-extra", "draw-extra",
                 "damage-extra", "gain-life-extra", "lose-life-extra", "destroy-extra", "plus-counter-extra",
                 "minus-counter-extra", "target-count", "num-missing"}

for _cid, _sev, _reason, *_ in PHRASES + TRIGGERS:
    check(_cid, _sev, _reason)
for _cid, _sev, _reason in [
    ("kw-missing", 3, "a Scryfall keyword (one the store always spells as its own variant) is missing from the definition"),
    ("kw-extra", 3, "the definition has a keyword the card's text and Scryfall's keywords don't"),
    ("num-missing", 2, "a number the text states appears nowhere in the ability's definition"),
    ("num-extra", 1, "an amount in the definition (2 or more) the ability's text never states"),
    ("target-count", 3, "the number of targets the text names differs from the ability's target specs"),
    ("target-optional", 2, "\"up to\" targets and optional target specs disagree"),
    ("color-extra", 2, "a filter names a color the ability's text doesn't"),
    ("color-missing", 1, "the text names a color the ability's definition never does"),
    ("type-extra", 2, "a filter names a card type the ability's text doesn't"),
    ("subtype-extra", 2, "a filter names a subtype the ability's text doesn't"),
    ("controller-extra", 1, "a filter's controller (you / an opponent) isn't in the ability's text"),
    ("trig-kind", 2, "a triggered ability's text doesn't read as a trigger"),
    ("once-each-turn", 3, "\"triggers only once each turn\" and the ability's once_per_turn disagree"),
    ("act-kind", 1, "an activated ability's text has no cost"),
    ("cost-mana", 3, "the mana in an activated ability's cost differs from its text"),
    ("cost-tap", 3, "{T} in an activated ability's cost and its Tap cost disagree"),
    ("cost-untap", 3, "{Q} in an activated ability's cost and its Untap cost disagree"),
    ("cost-sacrifice", 3, "sacrifice in an activated ability's cost and its costs disagree"),
    ("cost-discard", 3, "discard in an activated ability's cost and its costs disagree"),
    ("cost-life", 3, "paying life in an activated ability's cost and its costs disagree"),
    ("cost-loyalty", 3, "a loyalty ability's cost differs from its text"),
    ("act-sorcery", 3, "\"activate only as a sorcery\" and the ability's sorcery_speed disagree"),
    ("act-once", 3, "\"activate only once each turn\" and the ability's once_per_turn disagree"),
    ("act-condition", 2, "\"activate only if/during ...\" with no condition on the ability"),
    ("text-drift", 2, "an ability's text isn't in the card's current Oracle text (errata since it was written?)"),
    ("ability-missing", 3, "a triggered or activated paragraph of the text has no ability carrying its text"),
]:
    check(_cid, _sev, _reason)


# ---------------------------------------------------------------------------
# main

def main():
    if len(sys.argv) < 2 or sys.argv[1].startswith("--"):
        sys.exit(__doc__)
    export = Path(sys.argv[1])
    out = Path(arg("--out", "target/card-lints.md"))
    out_json = Path(arg("--json", str(out.with_suffix(".json"))))
    top = int(arg("--top", "300"))
    enabled = set(args_after("--check")) or None
    sets = [s.lower() for s in args_after("--set")]

    index = json.loads((export / "index.json").read_text())
    oids = set(index)
    if sets:
        keep = set()
        for s in sets:
            m = json.loads((export / "sets" / f"{s}.json").read_text())
            keep |= {e[1] for e in m["entries"] if e[2] == "implemented"}
        oids &= keep
    scry = oracle_cards(arg("--oracle", "target/oracle-cards.jsonl"))

    defs = {oid: json.loads((export / "defs" / f"{oid}.json").read_text()) for oid in sorted(oids) if oid in scry}
    cards = [Card(oid, defn, scry[oid]) for oid, defn in defs.items()]
    calibrate(cards)
    if "--selftest" in sys.argv:
        return selftest(defs, scry, int(arg("--samples", "300")))

    for c in cards:
        run_checks(c, enabled)
        for cid, _ in c.findings:
            HITS[cid] += 1

    write(cards, out, out_json, top, sets)


def calibrate(cards):
    """Keywords the store always writes as their own variant: Scryfall
    keywords whose name is in the definition of nearly every implemented card
    Scryfall gives it (measured on the cards checked, so a keyword whose
    builder expands into other effects never counts as missing)."""
    seen, found = Counter(), Counter()
    for c in cards:
        for k in c.sc.get("keywords", []):
            seen[k] += 1
            if uses_name(c.all, camel(k)):
                found[k] += 1
    RELIABLE_KW.update(k for k in seen if seen[k] >= 8 and found[k] / seen[k] >= 0.9)


# ---------------------------------------------------------------------------
# self-test: how many planted mistakes the checks catch

def _walk(node):
    if isinstance(node, dict):
        yield node
        for v in node.values():
            yield from _walk(v)
    elif isinstance(node, list):
        for v in node:
            yield from _walk(v)


def _activated(d):
    return [n["Activated"] for n in _walk(d["abilities"]) if isinstance(n.get("Activated"), dict)
            and n["Activated"].get("text") and not n["Activated"].get("mana_ability")]


def _drop_ability(d, rng, sc):
    kws = [k.lower() for k in sc.get("keywords", [])]
    cand = [i for i, a in enumerate(d["abilities"]) if isinstance(a, dict) and any(
        isinstance(a.get(k), dict) and a[k].get("text") and not keyword_line(a[k]["text"].lower(), kws)
        for k in ("Triggered", "Activated"))]
    if cand:
        del d["abilities"][rng.choice(cand)]
        return True


def _number(d, rng, sc):
    cand = [n for n in _walk(d["abilities"]) if isinstance(n.get("Fixed"), int) and n["Fixed"] >= 1]
    if cand:
        rng.choice(cand)["Fixed"] += 1
        return True


def _tap(d, rng, sc):
    a = _activated(d)
    if a:
        x = rng.choice(a)
        x["costs"].remove("Tap") if "Tap" in x["costs"] else x["costs"].append("Tap")
        return True


def _mana(d, rng, sc):
    a = [x for x in _activated(d) if any(isinstance(c, dict) and "Mana" in c for c in x["costs"])]
    if a:
        next(c for c in rng.choice(a)["costs"] if isinstance(c, dict) and "Mana" in c)["Mana"]["symbols"].append(
            {"Generic": 1})
        return True


def _flag(field, pick):
    def mutate(d, rng, sc):
        a = pick(d)
        if a:
            x = rng.choice(a)
            x[field] = not x.get(field)
            return True
    return mutate


def _specs(d):
    return [n for n in _walk(d["abilities"]) if "different_controller_from" in n and not n.get("any_number")]


def _drop_target(d, rng, sc):
    holders = [n for n in _walk(d["abilities"]) if isinstance(n.get("targets"), list) and n["targets"]]
    if holders:
        rng.choice(holders)["targets"].pop()
        return True


def _keyword(d, rng, sc):
    cand = [i for i, a in enumerate(d["abilities"]) if isinstance(a, dict) and isinstance(a.get("Keyword"), str)]
    if cand:
        del d["abilities"][rng.choice(cand)]
        return True


def _swap(key, table):
    def mutate(d, rng, sc):
        cand = [n for n in _walk(d["abilities"]) if isinstance(n.get(key), str) and n[key] in table
                or isinstance(n.get(key), list) and len(n[key]) == 1 and n[key][0] in table]
        if cand:
            n = rng.choice(cand)
            n[key] = [table[n[key][0]]] if isinstance(n[key], list) else table[n[key]]
            return True
    return mutate


def _trigger(d, rng, sc):
    table = {"Entered": "Attacked", "Attacked": "SpellCast", "SpellCast": "Entered"}
    cand = [n for n in _walk(d["abilities"]) if isinstance(n.get("On"), dict) and n["On"].get("kind") in table]
    if cand:
        n = rng.choice(cand)
        n["On"]["kind"] = table[n["On"]["kind"]]
        return True


def _optional_effect(d, rng, sc):
    cand = [n for n in _walk(d["abilities"]) if isinstance(n.get("effect"), dict) and "Optional" not in n["effect"]
            and isinstance(n.get("text"), str)]
    if cand:
        n = rng.choice(cand)
        n["effect"] = {"Optional": {"effect": n["effect"]}}
        return True


MUTATIONS = [
    ("drop a triggered or activated ability", _drop_ability),
    ("change a fixed amount by one", _number),
    ("add or remove {T} in an activated cost", _tap),
    ("add {1} to an activated cost", _mana),
    ("flip an activated ability's sorcery speed", _flag("sorcery_speed", lambda d: [
        x for x in _activated(d) if not any(isinstance(c, dict) and "Loyalty" in c for c in x["costs"])])),
    ("flip an activated ability's once each turn", _flag("once_per_turn", _activated)),
    ("flip a target spec's \"up to\"", _flag("optional", _specs)),
    ("drop a target spec", _drop_target),
    ("drop a keyword", _keyword),
    ("swap a filter's controller", _swap("Controller", {"You": "Opponent", "Opponent": "You"})),
    ("swap a one-color filter's color", _swap("Color", {"White": "Blue", "Blue": "Black", "Black": "Red",
                                                         "Red": "Green", "Green": "White"})),
    ("swap a one-type filter's card type", _swap("Type", {"Creature": "Artifact", "Artifact": "Enchantment",
                                                           "Enchantment": "Land", "Land": "Creature"})),
    ("swap a trigger's event (enters / attacks / cast)", _trigger),
    ("make an ability's effect optional", _optional_effect),
]


def selftest(defs, scry, n):
    """Plants each kind of mistake in up to `n` random definitions and counts
    the ones that get a finding they didn't have: the checks' recall."""
    import copy
    import random

    rng = random.Random(7)
    base = {}
    oids = sorted(defs)
    print("| Planted mistake | Caught | Checks that caught it |\n|---|---:|---|")
    for label, mutate in MUTATIONS:
        tried = caught = 0
        by = Counter()
        for oid in rng.sample(oids, len(oids)):
            if tried >= n:
                break
            d = copy.deepcopy(defs[oid])
            if not mutate(d, rng, scry[oid]):
                continue
            if oid not in base:
                c = Card(oid, defs[oid], scry[oid])
                run_checks(c, None)
                base[oid] = Counter(cid for cid, _ in c.findings)
            c = Card(oid, d, scry[oid])
            run_checks(c, None)
            new = Counter(cid for cid, _ in c.findings) - base[oid]
            tried += 1
            if new:
                caught += 1
                by.update(new.keys())
        checks = ", ".join(f"`{k}` {v}" for k, v in by.most_common(3))
        print(f"| {label} | {caught}/{tried} ({100 * caught / max(tried, 1):.0f}%) | {checks} |")


def score(c):
    """Severities summed, each check counted at most twice per card (one
    mistake repeated across abilities shouldn't outrank two different ones)."""
    n = Counter(cid for cid, _ in c.findings)
    return sum(SEVERITY[cid] * min(k, 2) for cid, k in n.items())


def write(cards, out, out_json, top, sets):
    ranked = sorted((c for c in cards if c.findings),
                    key=lambda c: (-score(c), -max(SEVERITY[cid] for cid, _ in c.findings), -len(c.findings), c.name))
    per_check_cards = Counter()
    for c in cards:
        for cid in {cid for cid, _ in c.findings}:
            per_check_cards[cid] += 1

    data = {
        "cards_checked": len(cards),
        "checks": {cid: {"severity": SEVERITY[cid], "reason": REASON[cid], "findings": HITS[cid],
                         "cards": per_check_cards[cid]} for cid in sorted(SEVERITY)},
        "cards": [{"oracle_id": c.oid, "name": c.name, "score": score(c),
                   "findings": [{"check": cid, "severity": SEVERITY[cid], "detail": d} for cid, d in c.findings]}
                  for c in ranked],
    }
    out.parent.mkdir(parents=True, exist_ok=True)
    out_json.write_text(json.dumps(data, indent=1, ensure_ascii=False) + "\n")

    L = ["# Card lints: definitions most likely wrong", ""]
    L.append("Generated by `scripts/card_lints.py` (its doc comment says how cards are read); regenerate, "
             "don't edit by hand. Each finding compares a card's Oracle text with its exported definition; "
             "a card's score is the sum of its findings' severities (3 high, 2 medium, 1 low). "
             "A finding is a lead for a rulings audit, not a verdict.")
    L.append("")
    scope = f"sets {', '.join(s.upper() for s in sets)}" if sets else "every implemented card"
    L.append(f"Cards checked: {len(cards)} ({scope}); cards with a finding: {len(ranked)}.")
    L.append("")
    L.append("## Checks")
    L.append("")
    L.append("| Check | Severity | Cards | Findings | What it means |")
    L.append("|---|---:|---:|---:|---|")
    for cid in sorted(SEVERITY, key=lambda k: (-SEVERITY[k], k)):
        L.append(f"| `{cid}` | {SEVERITY[cid]} | {per_check_cards[cid]} | {HITS[cid]} | {REASON[cid]} |")
    L.append("")
    L.append(f"## Most suspicious cards (top {min(top, len(ranked))})")
    L.append("")
    for c in ranked[:top]:
        L.append(f"### {c.name} — score {score(c)}")
        L.append("")
        L.append(f"`{c.oid}`")
        L.append("")
        for cid, d in c.findings:
            L.append(f"- `{cid}` ({SEVERITY[cid]}): {d.replace('|', '/')}")
        L.append("")
    out.write_text("\n".join(L))
    print(f"{len(cards)} cards, {len(ranked)} with findings; wrote {out} and {out_json}", file=sys.stderr)


if __name__ == "__main__":
    main()
