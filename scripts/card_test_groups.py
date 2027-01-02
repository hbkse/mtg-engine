#!/usr/bin/env python3
"""card_test_groups.py: the card suite's test binaries, for people and CI.

The card suite (`tests/cards/`) is several test binaries, so each compiles in
well under 5 GB (CI's machines have 8 GB):

- `cards_checks` (root `tests/cards/main_checks.rs`): the checks over every
  card (`card_data`, `smoke_all_cards`, `queries_agreement`, `printings`,
  `words`), narrowed with `CARDS_SET` / `CARDS_PART`;
- `cards_<from>_<to>` (or `cards_<from>`; root `tests/cards/main_<from>_<to>.rs`):
  the card tests `tests/cards/cards_<set>_<colour>.rs` (and `cards_<set>.rs`)
  of the sets whose code is in that range, compared on its first letters:
  `cards_g_k` holds every set whose code starts with g to k, `cards_ma_mk`
  would hold `mat` and `mkm`, and `cards_0_b` the codes starting with a
  digit, a or b. The `[[test]]` entries in `Cargo.toml` are the list of
  binaries; a test file's binary follows from its file name alone, so adding a
  set adds its files to the one binary whose range holds its code, and nothing
  else moves. When a binary outgrows the budget (a compile peak near 4 GB,
  `CARGO_BUILD_JOBS=2`), split its range in two: a new `[[test]]` entry and
  root, then `sync`.

Usage:
  card_test_groups.py --json         [{binary, sets, modules}] per binary
  card_test_groups.py binary-of <set>   the binary a set's test files go in
  card_test_groups.py sync           rewrite each root's `mod` list from the
                                     test files there are
  card_test_groups.py check          exit 1 unless every test file is a module
                                     of its binary's root, and only there
  card_test_groups.py affected [--base REF | PATH...]
                                     which binaries a change touches (the
                                     paths given, or `git diff --name-only
                                     REF`): {"binaries": [...], "cards_set":
                                     "<codes>" | null}. A card or token file
                                     reaches the binaries whose test files
                                     name its constant, plus cards_checks
                                     narrowed to the card's home set; a test
                                     file its binary; docs, CI, scripts, the
                                     engine suite, wasm, the opponent and turbo
                                     nothing;
                                     anything else (the engine, the harness, the
                                     helpers, the data) every binary with the
                                     full sweep (cards_set null).
"""
import json
import os
import re
import subprocess
import sys
import tomllib

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
TESTS = os.path.join(ROOT, 'tests', 'cards')
CHECKS = 'cards_checks'
# The checks over every card: modules of cards_checks.
CHECK_MODULES = ['card_data', 'printings', 'queries_agreement', 'smoke_all_cards', 'words']
MOD_LINE = re.compile(r'^mod (cards_[a-z0-9_]+);$')


def binaries():
    """The card suite's binaries from Cargo.toml: [(name, root path)]."""
    with open(os.path.join(ROOT, 'Cargo.toml'), 'rb') as f:
        manifest = tomllib.load(f)
    out = []
    for t in manifest.get('test', []):
        if t['name'].startswith('cards_'):
            out.append((t['name'], os.path.join(ROOT, t['path'])))
    return out


def card_binaries():
    return [(n, p) for n, p in binaries() if n != CHECKS]


def span(name):
    """`cards_g_k` -> ('g', 'k'); `cards_c` -> ('c', 'c')."""
    parts = name[len('cards_'):].split('_')
    return parts[0], parts[-1]


def in_span(code, lo, hi):
    return code[:len(lo)] >= lo and code[:len(hi)] <= hi


def set_of(module):
    """`cards_snc_red` -> `snc`; `cards_big` -> `big`."""
    return module[len('cards_'):].split('_')[0]


def binary_of(code):
    found = [n for n, _ in card_binaries() if in_span(code, *span(n))]
    if len(found) != 1:
        sys.exit(f"card_test_groups: set code `{code}` is in {len(found)} binaries' ranges "
                 f"({', '.join(found) or 'none'}); the ranges in Cargo.toml must cover every code once")
    return found[0]


def modules():
    """Every card test file's module name."""
    return sorted(f[:-3] for f in os.listdir(TESTS) if f.startswith('cards_') and f.endswith('.rs'))


def wanted():
    """binary -> its modules, by the ranges."""
    out = {n: [] for n, _ in card_binaries()}
    for m in modules():
        out[binary_of(set_of(m))].append(m)
    return out


def registered(path):
    with open(path) as f:
        return [m.group(1) for line in f if (m := MOD_LINE.match(line.rstrip('\n')))]


def sync():
    want = wanted()
    for name, path in card_binaries():
        with open(path) as f:
            lines = f.read().split('\n')
        first = next((i for i, l in enumerate(lines) if MOD_LINE.match(l)), None)
        rest = [l for l in lines if not MOD_LINE.match(l)]
        at = first if first is not None else len(rest)
        if first is None:
            while at > 0 and rest[at - 1] == '':
                at -= 1
            rest.insert(at, '')
            at += 1
        new = rest[:at] + [f'mod {m};' for m in want[name]] + rest[at:]
        if new != lines:
            with open(path, 'w') as f:
                f.write('\n'.join(new))
            print(f"rewrote {os.path.relpath(path, ROOT)}")


def check():
    errors = []
    want = wanted()
    seen = {}
    for name, path in card_binaries():
        if not os.path.exists(path):
            errors.append(f"{name}: no root {os.path.relpath(path, ROOT)}")
            continue
        have = registered(path)
        for m in have:
            seen.setdefault(m, []).append(name)
        for m in sorted(set(want[name]) - set(have)):
            errors.append(f"{m}: not a module of {name} ({os.path.relpath(path, ROOT)})")
        for m in sorted(set(have) - set(want[name])):
            errors.append(f"{m}: a module of {name}, but its set's binary is "
                          f"{binary_of(set_of(m))}" if os.path.exists(os.path.join(TESTS, m + '.rs'))
                          else f"{m}: a module of {name} with no file")
    for m, where in seen.items():
        if len(where) > 1:
            errors.append(f"{m}: a module of {', '.join(where)}")
    if errors:
        print('\n'.join(errors), file=sys.stderr)
        print("card_test_groups: run `python3 scripts/card_test_groups.py sync`", file=sys.stderr)
        sys.exit(1)


def listing():
    want = wanted()
    out = [{'binary': CHECKS, 'sets': [], 'modules': CHECK_MODULES}]
    for name, _ in card_binaries():
        sets = sorted({set_of(m) for m in want[name]})
        out.append({'binary': name, 'sets': sets, 'modules': want[name]})
    return out


def constant_users(constant):
    """The card-test binaries whose test files name `constant`."""
    word = re.compile(r'\b' + re.escape(constant) + r'\b')
    found = set()
    for m in modules():
        with open(os.path.join(TESTS, m + '.rs')) as f:
            if word.search(f.read()):
                found.add(binary_of(set_of(m)))
    return found


# What no card test binary is built from or reads.
NOT_CARD_SUITE = re.compile(
    r'\.md$|^(\.[a-z]+|scripts|examples|rules|schema|wasm|crates/(opponent|turbo)'
    r'|crates/testing/tests)/|^tests/card_registry[a-z0-9_]*\.rs$')


def affected(paths):
    every = [n for n, _ in binaries()]
    hit, sets, full = set(), set(), False
    for p in paths:
        p = p.strip()
        if not p:
            continue
        base = os.path.basename(p)
        stem = base[:-3] if base.endswith('.rs') else base
        if NOT_CARD_SUITE.search(p):
            continue
        if m := re.match(r'^crates/cards/sets/([a-z0-9]+)/src/defs/[a-z0-9_]+\.rs$', p):
            hit |= constant_users(stem.upper())
            hit.add(CHECKS)
            sets.add(m.group(1))
        elif re.match(r'^crates/cards/sets/[a-z0-9]+/src/lib\.rs$', p):
            continue  # generated with the card files
        elif re.match(r'^crates/cards/tokens/src/defs/[a-z0-9_]+\.rs$', p) and stem != 'mod':
            hit |= constant_users(stem.upper())
            hit.add(CHECKS)
            full = True  # which sets' cards make it isn't known here
        elif p.startswith('tests/cards/'):
            if stem.startswith('cards_') and os.path.exists(os.path.join(TESTS, base)):
                hit.add(binary_of(set_of(stem)))
            elif stem in CHECK_MODULES or stem == 'main_checks':
                hit.add(CHECKS)
                full = True
            else:
                root = {os.path.basename(r): n for n, r in binaries()}.get(base)
                if root:
                    hit.add(root)
                    full = full or root == CHECKS
                else:
                    return {'binaries': every, 'cards_set': None}
        elif p in ('crates/cards/src/blocked.rs', 'crates/cards/src/excluded.rs'):
            hit.add(CHECKS)
            full = True
        else:
            return {'binaries': every, 'cards_set': None}
    order = {n: i for i, n in enumerate(every)}
    return {'binaries': sorted(hit, key=order.get),
            'cards_set': None if full or not sets else ','.join(sorted(sets))}


def main(args):
    if not args or args[0] in ('-h', '--help'):
        print(__doc__)
        return
    cmd = args[0]
    if cmd == '--json':
        print(json.dumps(listing(), indent=1))
    elif cmd == 'binary-of':
        print(binary_of(args[1].lower()))
    elif cmd == 'sync':
        sync()
    elif cmd == 'check':
        check()
    elif cmd == 'affected':
        if args[1:2] == ['--base']:
            out = subprocess.run(['git', 'diff', '--name-only', args[2]], cwd=ROOT,
                                 capture_output=True, text=True, check=True).stdout
            paths = out.split('\n')
        else:
            paths = args[1:] or sys.stdin.read().split('\n')
        print(json.dumps(affected(paths)))
    else:
        sys.exit(f"card_test_groups: unknown command `{cmd}` (--help)")


if __name__ == '__main__':
    main(sys.argv[1:])
