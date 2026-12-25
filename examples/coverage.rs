//! Reports how many cards the engine implements.
//!
//! The terminal report reads the set manifests (`cards::sets()`, generated
//! from `data/sets/*.json`, the card store and the blocked and excluded
//! lists): for every set in the data, how many of its cards are
//! implemented, blocked and excluded, then the blocked cards grouped by the
//! primitive they need (the engine's work queue) and the excluded cards by
//! reason.
//!
//! `--html` writes the same as a static page: the overall percentage over
//! unique cards (a reprint counts once), a table of the sets (newest first,
//! sortable and filterable) with each set's cards and their statuses, the
//! blocked cards grouped by missing piece (ranked by how many cards each
//! unlocks) and the excluded cards by reason. It covers the sets the set
//! index `data/index.json` (`scripts/fetch_cards.py --index`) gives cards
//! for (core, expansion, masters, draft_innovation), fetched into
//! `data/sets/` or not, and every other set in `data/sets/`, such as the
//! Commander decks. The page isn't committed.
//!
//!     cargo run --example coverage            # summary per set, blocked and excluded cards
//!     cargo run --example coverage -- --list  # also list each set's missing cards, and the kind of the left-out ones
//!     cargo run --example coverage -- --html [file]  # the page (default target/coverage.html)

use mtg_engine::OracleId;
use mtg_engine::cards::{self, Status};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(i) = args.iter().position(|a| a == "--html") {
        let path = args
            .get(i + 1)
            .filter(|a| !a.starts_with("--"))
            .cloned()
            .unwrap_or_else(|| "target/coverage.html".into());
        html(&path);
        return;
    }
    terminal(args.iter().any(|a| a == "--list"));
}

/// A card's name, from the data (every card in a manifest has one).
fn names() -> BTreeMap<OracleId, String> {
    let mut names = BTreeMap::new();
    for path in data_files() {
        let cards: Vec<Value> =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        for c in cards {
            names
                .entry(OracleId::new(c["oracle_id"].as_str().unwrap()))
                .or_insert_with(|| c["name"].as_str().unwrap().to_string());
        }
    }
    names
}

fn data_files() -> Vec<std::path::PathBuf> {
    let mut paths: Vec<_> = std::fs::read_dir("data/sets")
        .expect("run from the repo root")
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .collect();
    paths.sort();
    paths
}

fn terminal(list: bool) {
    let names = names();
    let name = |id: &OracleId| names.get(id).cloned().unwrap_or_else(|| id.to_string());
    let (mut done_total, mut cards_total) = (0, 0);
    for set in cards::sets() {
        let count = |f: fn(&Status) -> bool| set.entries.iter().filter(|e| f(&e.status)).count();
        let done = count(|s| *s == Status::Implemented);
        let blocked = count(|s| matches!(s, Status::Blocked(_)));
        let excluded = count(|s| matches!(s, Status::Excluded(_)));
        done_total += done;
        cards_total += set.entries.len();
        let mut extra = String::new();
        if blocked > 0 {
            extra += &format!(", {blocked} blocked");
        }
        if excluded > 0 {
            extra += &format!(", {excluded} excluded");
        }
        println!(
            "{} ({}): {done} of {} cards implemented{extra}",
            set.name,
            set.code.to_uppercase(),
            set.entries.len()
        );
    }
    println!("All sets: {done_total} of {cards_total} cards implemented");

    // primitive -> card names
    let mut by_need: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
    let mut blocked_cards = BTreeSet::new();
    for b in cards::blocked() {
        blocked_cards.insert(b.card.clone());
        by_need.entry(b.needs).or_default().insert(name(&b.card));
    }
    println!("\nblocked: {}", blocked_cards.len());
    for (need, names) in by_need {
        let names: Vec<String> = names.into_iter().collect();
        println!("  {need} ({}): {}", names.len(), names.join(", "));
    }
    let mut by_reason: BTreeMap<cards::Exclusion, Vec<String>> = BTreeMap::new();
    for e in cards::excluded() {
        by_reason.entry(e.reason).or_default().push(name(&e.card));
    }
    println!("\nexcluded: {}", cards::excluded().count());
    for (reason, mut names) in by_reason {
        names.sort();
        println!(
            "  {} ({}): {}",
            reason.describe(),
            names.len(),
            names.join(", ")
        );
    }

    if list {
        for set in cards::sets() {
            let missing: Vec<_> = set
                .entries
                .iter()
                .filter(|e| e.status != Status::Implemented)
                .collect();
            if missing.is_empty() {
                continue;
            }
            println!("\nmissing from {}:", set.code.to_uppercase());
            for e in missing {
                println!(
                    "  {:>4} {}{}",
                    e.number,
                    name(&e.card),
                    match e.status {
                        Status::Blocked(needs) => format!(" [blocked: needs {}]", needs.join("; ")),
                        Status::Excluded(reason) => format!(" [excluded: {}]", reason.describe()),
                        _ => left_out(&e.card)
                            .map(|kind| format!(" [left out: {kind}]"))
                            .unwrap_or_default(),
                    }
                );
            }
        }
    }
}

/// A card's status for the page: 0 implemented, 1 blocked, 2 excluded,
/// 3 missing, and the reason, for a missing one its kind (`left_out`).
fn status(id: &OracleId) -> (u8, Option<String>) {
    if implemented(id) {
        return (0, None);
    }
    let needs: Vec<&str> = cards::blocked()
        .filter(|b| b.card == *id)
        .map(|b| b.needs)
        .collect();
    if !needs.is_empty() {
        return (1, Some(needs.join("; ")));
    }
    if let Some(reason) = cards::excluded_reason(id) {
        return (2, Some(reason.describe().to_string()));
    }
    (3, left_out(id).map(str::to_string))
}

/// Why the engine doesn't take on a missing card that isn't blocked or
/// excluded one by one: its kind, from the set index (`left_out` in
/// `scripts/fetch_cards.py`), or `None` for a card still to write.
fn left_out(id: &OracleId) -> Option<&'static str> {
    static KINDS: std::sync::LazyLock<BTreeMap<OracleId, String>> =
        std::sync::LazyLock::new(|| {
            let kind = |c: &Value| {
                let id = OracleId::new(c[0].as_str()?);
                Some((id, c[3].as_str()?.to_string()))
            };
            let cards = index()["cards"].as_array().into_iter().flatten();
            cards.filter_map(kind).collect()
        });
    KINDS.get(id).map(String::as_str)
}

/// The set index.
fn index() -> &'static Value {
    static INDEX: std::sync::LazyLock<Value> = std::sync::LazyLock::new(|| {
        serde_json::from_str(
            &std::fs::read_to_string("data/index.json")
                .expect("no data/index.json: run `python3 scripts/fetch_cards.py --index`"),
        )
        .expect("data/index.json")
    });
    &INDEX
}

/// Whether the card store has the card (by the manifests, which know it
/// without building the card).
fn implemented(id: &OracleId) -> bool {
    implemented_cards().contains(id)
}

/// Every card the store has (by the manifests).
fn implemented_cards() -> &'static BTreeSet<OracleId> {
    static IMPLEMENTED: std::sync::LazyLock<BTreeSet<OracleId>> = std::sync::LazyLock::new(|| {
        cards::sets()
            .iter()
            .flat_map(|set| set.entries)
            .filter(|e| e.status == Status::Implemented)
            .map(|e| e.card.clone())
            .collect()
    });
    &IMPLEMENTED
}

fn html(path: &str) {
    let index = index();
    let index_cards = index["cards"].as_array().unwrap();

    // Every card on the page: the index's, then those of the sets it lists
    // without cards.
    let mut cards_out: Vec<Value> = vec![];
    let mut position: BTreeMap<OracleId, usize> = BTreeMap::new();
    let add = |id: OracleId,
               name: &str,
               cards_out: &mut Vec<Value>,
               position: &mut BTreeMap<OracleId, usize>| {
        let (s, reason) = status(&id);
        position.insert(id, cards_out.len());
        cards_out.push(json!([name, s, reason]));
    };
    for c in index_cards {
        let id = OracleId::new(c[0].as_str().unwrap());
        add(id, c[1].as_str().unwrap(), &mut cards_out, &mut position);
    }
    let names = names();
    for e in cards::sets().iter().flat_map(|set| set.entries) {
        if !position.contains_key(&e.card) {
            add(
                e.card.clone(),
                &names[&e.card],
                &mut cards_out,
                &mut position,
            );
        }
    }

    let mut sets_out = vec![];
    let mut other_sets: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    let mut unique: BTreeSet<usize> = BTreeSet::new();
    for s in index["sets"].as_array().unwrap() {
        let code = s["code"].as_str().unwrap();
        let manifest = cards::manifest(code);
        let entries: Vec<(String, usize)> = match (s["cards"].as_array(), manifest) {
            (Some(printed), _) => printed
                .iter()
                .map(|p| {
                    let number = p[0].as_str().unwrap().to_string();
                    (number, p[1].as_u64().unwrap() as usize)
                })
                .collect(),
            (None, Some(m)) => m
                .entries
                .iter()
                .map(|e| (e.number.to_string(), position[&e.card]))
                .collect(),
            (None, None) => {
                let reason = if s["digital"].as_bool() == Some(true) {
                    "digital only".to_string()
                } else {
                    s["set_type"].as_str().unwrap().to_string()
                };
                other_sets
                    .entry(reason)
                    .or_default()
                    .push(json!([code, s["name"], s["released"]]));
                continue;
            }
        };
        unique.extend(entries.iter().map(|(_, i)| i));
        // Fetched: the data file lists the whole set.
        let fetched = manifest.is_some_and(|m| m.entries.len() >= entries.len());
        sets_out.push(json!({
            "code": code,
            "name": s["name"],
            "released": s["released"],
            "type": s["set_type"],
            "fetched": fetched,
            "cards": entries,
        }));
    }
    let count = |st: u8| {
        unique
            .iter()
            .filter(|&&i| cards_out[i][1].as_u64() == Some(st as u64))
            .count()
    };
    let summary = json!({
        "unique": unique.len(),
        "implemented": count(0),
        "blocked": count(1),
        "excluded": count(2),
        "generated": index["generated"],
    });

    // Blocked cards by missing piece: how many cards need it, and how many
    // it alone would unlock (their only missing piece).
    let mut needs: BTreeMap<&str, Vec<&OracleId>> = BTreeMap::new();
    let mut needs_of: BTreeMap<&OracleId, usize> = BTreeMap::new();
    for b in cards::blocked() {
        needs.entry(b.needs).or_default().push(&b.card);
        *needs_of.entry(&b.card).or_default() += 1;
    }
    let mut blocked_out: Vec<Value> = needs
        .iter()
        .map(|(need, ids)| {
            let unlocks = ids.iter().filter(|id| needs_of[*id] == 1).count();
            json!({
                "need": need,
                "unlocks": unlocks,
                "cards": ids.iter().map(|id| position.get(*id)).collect::<Vec<_>>(),
            })
        })
        .collect();
    blocked_out.sort_by_key(|b| {
        (
            std::cmp::Reverse(b["unlocks"].as_u64()),
            std::cmp::Reverse(b["cards"].as_array().map(Vec::len)),
        )
    });
    let mut excluded_out: BTreeMap<&str, Vec<Option<&usize>>> = BTreeMap::new();
    for e in cards::excluded() {
        excluded_out
            .entry(e.reason.describe())
            .or_default()
            .push(position.get(&e.card));
    }
    let data = json!({
        "summary": summary,
        "cards": cards_out,
        "sets": sets_out,
        "other_sets": other_sets,
        "blocked": blocked_out,
        "excluded": excluded_out,
    });
    let data = serde_json::to_string(&data).unwrap().replace("</", "<\\/");
    let page = PAGE.replace("/*DATA*/null", &data);
    if let Some(dir) = std::path::Path::new(path).parent() {
        std::fs::create_dir_all(dir).ok();
    }
    std::fs::write(path, page).unwrap_or_else(|e| panic!("write {path}: {e}"));
    println!(
        "wrote {path}: {} of {} cards implemented, {} excluded, {} blocked",
        count(0),
        unique.len(),
        count(2),
        count(1),
    );
}

const PAGE: &str = r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Card Coverage</title>
<style>
:root {
  --bg: #fafaf8; --surface: #ffffff; --ink: #1c1c1a; --ink-2: #55554f; --muted: #8a8a84;
  --line: #e4e4de; --track: #ecece6;
  --implemented: #0ca30c; --blocked: #fab219; --excluded: #8a8a86;
  --accent: #2f5fd0;
}
@media (prefers-color-scheme: dark) {
  :root:not([data-theme="light"]) {
    --bg: #121211; --surface: #1a1a19; --ink: #ececea; --ink-2: #b4b4ae; --muted: #85857f;
    --line: #2e2e2b; --track: #2a2a27; --excluded: #9a9a94; --accent: #86a8f5;
  }
}
:root[data-theme="dark"] {
  --bg: #121211; --surface: #1a1a19; --ink: #ececea; --ink-2: #b4b4ae; --muted: #85857f;
  --line: #2e2e2b; --track: #2a2a27; --excluded: #9a9a94; --accent: #86a8f5;
}
* { box-sizing: border-box; }
body { margin: 0; background: var(--bg); color: var(--ink);
  font: 14px/1.45 system-ui, -apple-system, "Segoe UI", sans-serif; }
main { max-width: 1100px; margin: 0 auto; padding: 24px 16px 64px; }
h1 { font-size: 22px; margin: 0 0 4px; }
h2 { font-size: 17px; margin: 36px 0 10px; }
.sub { color: var(--ink-2); margin: 0 0 20px; }
.tiles { display: grid; grid-template-columns: repeat(auto-fit, minmax(170px, 1fr)); gap: 12px; }
.tile { background: var(--surface); border: 1px solid var(--line); border-radius: 10px; padding: 14px 16px; }
.tile .v { font-size: 28px; font-weight: 650; font-variant-numeric: tabular-nums; }
.tile .l { color: var(--ink-2); font-size: 13px; }
.bar { display: flex; gap: 2px; height: 10px; background: var(--track); border-radius: 5px; overflow: hidden; min-width: 80px; }
.bar span { display: block; height: 100%; }
.bar .i { background: var(--implemented); } .bar .b { background: var(--blocked); } .bar .e { background: var(--excluded); }
.big-bar { height: 14px; border-radius: 7px; margin: 16px 0 6px; }
.legend { display: flex; flex-wrap: wrap; gap: 14px; color: var(--ink-2); font-size: 13px; }
.legend i { display: inline-block; width: 10px; height: 10px; border-radius: 3px; margin-right: 6px; vertical-align: -1px; }
.controls { display: flex; flex-wrap: wrap; gap: 10px; align-items: center; margin-bottom: 10px; }
input[type=search], select { font: inherit; color: var(--ink); background: var(--surface);
  border: 1px solid var(--line); border-radius: 8px; padding: 6px 10px; }
input[type=search] { flex: 1 1 220px; }
label.check { color: var(--ink-2); display: flex; gap: 6px; align-items: center; }
.table-wrap { overflow-x: auto; background: var(--surface); border: 1px solid var(--line); border-radius: 10px; }
table { border-collapse: collapse; width: 100%; }
th, td { padding: 7px 10px; text-align: left; border-bottom: 1px solid var(--line); white-space: nowrap; }
th { font-weight: 600; color: var(--ink-2); font-size: 12px; cursor: pointer; user-select: none; position: sticky; top: 0; background: var(--surface); }
th[data-sort]::after { content: ""; }
th.asc::after { content: " \2191"; } th.desc::after { content: " \2193"; }
td.num, th.num { text-align: right; font-variant-numeric: tabular-nums; }
tr.set { cursor: pointer; }
tr.set:hover td { background: color-mix(in srgb, var(--accent) 7%, transparent); }
tr.set td.bar-cell { width: 28%; min-width: 120px; }
.pct { color: var(--ink-2); font-variant-numeric: tabular-nums; }
.badge { font-size: 11px; color: var(--muted); border: 1px solid var(--line); border-radius: 999px; padding: 0 6px; margin-left: 6px; }
tr.detail > td { padding: 0 10px 14px; background: var(--bg); white-space: normal; }
.cards { columns: 3 260px; column-gap: 20px; font-size: 13px; padding-top: 10px; }
.card { break-inside: avoid; padding: 2px 0; display: flex; gap: 6px; align-items: baseline; }
.card .n { color: var(--muted); min-width: 34px; text-align: right; font-variant-numeric: tabular-nums; }
.card .r { color: var(--muted); font-size: 12px; }
.dot { display: inline-block; width: 8px; height: 8px; border-radius: 50%; flex: none; }
.s0 { background: var(--implemented); } .s1 { background: var(--blocked); } .s2 { background: var(--excluded); }
.s3 { background: transparent; box-shadow: inset 0 0 0 1.5px var(--muted); }
.group { background: var(--surface); border: 1px solid var(--line); border-radius: 10px; padding: 12px 14px; margin-bottom: 10px; }
.group h3 { font-size: 14px; margin: 0 0 4px; }
.group p { margin: 0; color: var(--ink-2); font-size: 13px; }
.empty { color: var(--muted); }
details summary { cursor: pointer; color: var(--ink-2); }
.oos { font-size: 13px; color: var(--ink-2); columns: 2 320px; }
</style>
</head>
<body>
<main>
<h1>Card coverage</h1>
<p class="sub" id="sub"></p>
<div class="tiles" id="tiles"></div>
<div class="bar big-bar" id="bigbar" role="img"></div>
<div class="legend">
  <span><i class="s0"></i>Implemented</span><span><i class="s1"></i>Blocked (needs an engine piece)</span>
  <span><i class="s2"></i>Excluded (out of the game the engine plays)</span><span><i class="s3" style="border-radius:50%"></i>Missing</span>
</div>

<h2>Sets</h2>
<div class="controls">
  <input type="search" id="q" placeholder="Filter by set name or code" aria-label="Filter sets">
  <select id="type" aria-label="Set type"><option value="">All set types</option></select>
  <label class="check"><input type="checkbox" id="started"> Only sets with implemented cards</label>
  <label class="check"><input type="checkbox" id="fetched"> Only fetched sets</label>
</div>
<div class="table-wrap"><table>
  <thead><tr>
    <th data-sort="released">Released</th><th data-sort="name">Set</th><th data-sort="type">Type</th>
    <th data-sort="total" class="num">Cards</th><th data-sort="implemented" class="num">Impl.</th>
    <th data-sort="blocked" class="num">Blocked</th><th data-sort="excluded" class="num">Excl.</th>
    <th data-sort="pct" class="num">Done</th><th>Progress</th>
  </tr></thead>
  <tbody id="sets"></tbody>
</table></div>

<h2>Blocked cards, by missing engine piece</h2>
<div id="blocked"></div>

<h2>Excluded cards, by reason</h2>
<div id="excluded"></div>

<h2>Other sets</h2>
<p class="sub" id="oos-sub"></p>
<div id="oos"></div>
</main>
<script>
const DATA = /*DATA*/null;
const C = DATA.cards;
const STATUS = ["implemented", "blocked", "excluded", "missing"];
const el = (tag, attrs = {}, ...kids) => {
  const e = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs)) k === "class" ? (e.className = v) : e.setAttribute(k, v);
  for (const k of kids) e.append(k);
  return e;
};
const pct = (n, d) => (d ? (100 * n / d) : 0);
const fmt = (x) => x.toFixed(x < 10 && x > 0 ? 1 : 0) + "%";
function bar(i, b, e, total, cls = "bar") {
  const d = el("div", { class: cls, role: "img",
    "aria-label": `${i} implemented, ${b} blocked, ${e} excluded of ${total}` });
  for (const [n, c, label] of [[i, "i", "implemented"], [e, "e", "excluded"], [b, "b", "blocked"]])
    if (n) d.append(el("span", { class: c, style: `width:${pct(n, total)}%`, title: `${n} ${label}` }));
  return d;
}
{
  const s = DATA.summary;
  document.getElementById("sub").textContent =
    `Every card of the sets below, by the set index of ${s.generated}, each counted once however many sets print it. The conspiracies, playtest cards and digital designs among them, which the engine doesn't play, count as missing.`;
  const tiles = document.getElementById("tiles");
  for (const [v, l] of [
    [fmt(pct(s.implemented, s.unique)), `implemented (${s.implemented.toLocaleString()} of ${s.unique.toLocaleString()} cards)`],
    [fmt(pct(s.implemented + s.excluded, s.unique)), "implemented or excluded"],
    [s.blocked.toLocaleString(), "blocked, waiting on an engine piece"],
  ]) tiles.append(el("div", { class: "tile" }, el("div", { class: "v" }, v), el("div", { class: "l" }, l)));
  const big = document.querySelector(".big-bar");
  big.replaceWith(bar(s.implemented, s.blocked, s.excluded, s.unique, "bar big-bar"));
}

// ----- sets
const sets = DATA.sets.map((s) => {
  const n = [0, 0, 0, 0];
  for (const [, i] of s.cards) n[C[i][1]]++;
  return { ...s, total: s.cards.length, implemented: n[0], blocked: n[1], excluded: n[2],
    pct: pct(n[0] + n[2], s.cards.length) };
});
const typeSel = document.getElementById("type");
for (const t of [...new Set(sets.map((s) => s.type))].sort()) typeSel.append(el("option", { value: t }, t));
let sortKey = "released", sortDir = -1;
const open = new Set();
function renderSets() {
  const q = document.getElementById("q").value.trim().toLowerCase();
  const type = typeSel.value, started = document.getElementById("started").checked,
    fetched = document.getElementById("fetched").checked;
  const rows = sets.filter((s) => (!q || s.name.toLowerCase().includes(q) || s.code.includes(q))
    && (!type || s.type === type) && (!started || s.implemented > 0) && (!fetched || s.fetched));
  rows.sort((a, b) => {
    const x = a[sortKey], y = b[sortKey];
    return (typeof x === "string" ? x.localeCompare(y) : x - y) * sortDir || a.code.localeCompare(b.code);
  });
  const body = document.getElementById("sets");
  body.replaceChildren();
  for (const s of rows) {
    const name = el("td", {}, s.name, el("span", { class: "badge" }, s.code.toUpperCase()));
    if (!s.fetched) name.append(el("span", { class: "badge", title: "not fetched into data/sets/: cards from the index" }, "index only"));
    const tr = el("tr", { class: "set", tabindex: "0", "aria-expanded": String(open.has(s.code)) },
      el("td", {}, s.released ?? ""), name, el("td", {}, s.type),
      el("td", { class: "num" }, String(s.total)), el("td", { class: "num" }, String(s.implemented)),
      el("td", { class: "num" }, String(s.blocked || "")), el("td", { class: "num" }, String(s.excluded || "")),
      el("td", { class: "num pct" }, fmt(s.pct)),
      el("td", { class: "bar-cell" }, bar(s.implemented, s.blocked, s.excluded, s.total)));
    const toggle = () => { open.has(s.code) ? open.delete(s.code) : open.add(s.code); renderSets(); };
    tr.addEventListener("click", toggle);
    tr.addEventListener("keydown", (e) => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); toggle(); } });
    body.append(tr);
    if (open.has(s.code)) body.append(el("tr", { class: "detail" }, el("td", { colspan: "9" }, cardList(s.cards))));
  }
  if (!rows.length) body.append(el("tr", {}, el("td", { colspan: "9", class: "empty" }, "No sets match.")));
  document.querySelectorAll("th[data-sort]").forEach((th) => {
    th.classList.toggle("asc", th.dataset.sort === sortKey && sortDir === 1);
    th.classList.toggle("desc", th.dataset.sort === sortKey && sortDir === -1);
  });
}
function cardList(entries) {
  const d = el("div", { class: "cards" });
  for (const [number, i] of entries) {
    const [name, st, reason] = C[i];
    const row = el("div", { class: "card", title: STATUS[st] + (reason ? ": " + reason : "") },
      el("span", { class: "n" }, number ?? ""), el("span", { class: "dot s" + st, "aria-label": STATUS[st] }), el("span", {}, name));
    if (reason) row.append(el("span", { class: "r" }, reason));
    d.append(row);
  }
  return d;
}
document.querySelectorAll("th[data-sort]").forEach((th) => th.addEventListener("click", () => {
  const k = th.dataset.sort;
  sortDir = k === sortKey ? -sortDir : (k === "name" || k === "type" ? 1 : -1);
  sortKey = k;
  renderSets();
}));
for (const id of ["q", "type", "started", "fetched"]) document.getElementById(id).addEventListener("input", renderSets);
renderSets();

// ----- blocked and excluded
const names = (list) => list.map((i) => (i == null ? "?" : C[i][0])).sort().join(", ");
const blocked = document.getElementById("blocked");
if (!DATA.blocked.length) blocked.append(el("p", { class: "empty" }, "No card is blocked."));
for (const b of DATA.blocked) blocked.append(el("div", { class: "group" },
  el("h3", {}, b.need),
  el("p", {}, `${b.cards.length} card${b.cards.length === 1 ? "" : "s"} need it; ${b.unlocks} would be unblocked by it alone: ${names(b.cards)}`)));
const excluded = document.getElementById("excluded");
const ex = Object.entries(DATA.excluded);
if (!ex.length) excluded.append(el("p", { class: "empty" }, "No card is excluded."));
for (const [reason, list] of ex) excluded.append(el("div", { class: "group" },
  el("h3", {}, `${reason} (${list.length})`), el("p", {}, names(list))));

// ----- other sets
const oos = Object.entries(DATA.other_sets).sort((a, b) => b[1].length - a[1].length);
document.getElementById("oos-sub").textContent =
  `${oos.reduce((n, [, l]) => n + l.length, 0)} sets aren't counted: tokens and other extras, products that only reprint cards, digital-only sets, and cards for other kinds of play.`;
const oosEl = document.getElementById("oos");
for (const [type, list] of oos) {
  const det = el("details", {}, el("summary", {}, `${type} (${list.length})`));
  det.append(el("div", { class: "oos" }, ...list.map(([code, name, rel]) => el("div", {}, `${rel ?? ""} ${name} (${code.toUpperCase()})`))));
  oosEl.append(det);
}
</script>
</body>
</html>
"##;
