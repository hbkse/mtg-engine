//! Measures how much of the Comprehensive Rules the code cites.
//!
//! The goal post for this project is that every numbered rule *in scope*
//! appears in the source somewhere (as `rule 601.2g`, `rules 510.1c-d`, ...).
//! A rule counts as covered when its exact number occurs in the source of
//! any crate (`src/` and each package's `src/` under `crates/`, outside `crates/cards/src/blocked.rs`,
//! which name rules still to implement). This tool
//! doesn't judge whether the citing code is *right*; tests do that.
//!
//! Scope = the core rules plus whatever the card data actually uses:
//! game concepts, card parts, the card types present in the data, zones, turn
//! structure, spells/abilities/effects, turn-based and state-based actions,
//! and only the keyword actions (701) and keyword abilities (702) that appear
//! in the card data of any set we implement (`data/sets/*.json`). Multiplayer,
//! casual variants and exotic card types (dungeons, battles, stickers, ...)
//! stay out until a set needs them.
//!
//!     cargo run --example rules_coverage                   # in-scope summary by section
//!     cargo run --example rules_coverage -- --all          # every section
//!     cargo run --example rules_coverage -- --missing 601  # uncovered in-scope rules in section 601
//!     cargo run --example rules_coverage -- --bogus        # citations that aren't real rules
//!     cargo run --example rules_coverage -- --with-skipped # count rules/SKIPPED.md as accounted for
//!     cargo run --example rules_coverage -- --missing 601 --with-skipped  # neither cited nor skipped
//!     cargo run --example rules_coverage -- --tested       # rules a rules_* test names, by section
//!     cargo run --example rules_coverage -- --missing 601 --tested  # neither tested nor skipped
//!     cargo run --example rules_coverage -- --bogus --tested  # numbers tests name that aren't rules
//!
//! A rule counts as *tested* when a `#[test]` function in
//! `crates/testing/tests/engine/rules_*.rs` names it: in the comments directly above the
//! function (doc or plain), in its body's comments, or in its name
//! (`rule_601_2g_...` reads as 601.2g). The numbers are read the same way as
//! citations. With `--tested`, rules/SKIPPED.md always counts as accounted for,
//! and the goal post is every in-scope rule tested or skipped.
//!
//! The rules' numbers come from `rules/index.txt`: one line per rule, with its
//! title where it's a heading, or the special terms it speaks of (what scope
//! is judged by). The rules themselves aren't in this repository: Wizards of
//! the Coast publishes them at <https://magic.wizards.com/en/rules>. With the
//! text version saved in `rules/` (any other `*.txt` name), `--missing` shows
//! each rule's words, and a new edition's numbers are taken over with
//!
//!     cargo run --example rules_coverage -- --write-index
//!
//! `rules/SKIPPED.md` records the in-scope rules deliberately left uncited
//! (section headers, multiplayer, set-specific mechanics, ...). Every rule
//! number on a `- ` bullet line before its ` — ` reason counts as skipped.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

const INDEX: &str = "rules/index.txt";

/// A line of the index.
struct Rule {
    id: String,
    /// A heading's title ("Casting Spells", "Kicker"); empty for a rule.
    title: String,
    /// The `OUT_OF_SCOPE_TERMS` its text has.
    terms: Vec<String>,
}

/// The rules document, when someone has put one in `rules/` (the latest).
fn rules_document() -> Option<String> {
    let dir = std::fs::read_dir("rules").expect("run from the repo root");
    let mut files: Vec<_> = dir
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "txt") && !p.ends_with("index.txt"))
        .collect();
    files.sort();
    std::fs::read_to_string(files.last()?).ok()
}

/// Rules 701.N and 702.N are headings (a keyword's name) but for the first
/// of each section; so are the bare section numbers.
fn is_heading(id: &str) -> bool {
    id.len() == 3
        || (["701.", "702."].iter().any(|s| id.starts_with(s))
            && id[4..].bytes().all(|b| b.is_ascii_digit())
            && &id[4..] != "1")
}

/// Writes the index from the rules document.
fn write_index(document: &str) {
    let mut out = String::from(
        "# The Comprehensive Rules' numbers: number, heading, special terms (examples/rules_coverage.rs).\n",
    );
    for (id, text) in parse_rules(document) {
        let title = if is_heading(&id) { text.as_str() } else { "" };
        let lower = text.to_lowercase();
        let terms: Vec<&str> = OUT_OF_SCOPE_TERMS
            .iter()
            .copied()
            .filter(|t| contains_word(&lower, t))
            .collect();
        let line = format!("{id}\t{title}\t{}", terms.join(","));
        out.push_str(line.trim_end());
        out.push('\n');
    }
    std::fs::write(INDEX, out).unwrap();
}

/// The index: every numbered rule.
fn read_index() -> Vec<Rule> {
    let text = std::fs::read_to_string(INDEX).expect("rules/index.txt (run from the repo root)");
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .map(|line| {
            let mut parts = line.split('\t');
            let mut next = || parts.next().unwrap_or("").to_string();
            Rule {
                id: next(),
                title: next(),
                terms: next()
                    .split(',')
                    .filter(|t| !t.is_empty())
                    .map(String::from)
                    .collect(),
            }
        })
        .collect()
}

/// Every numbered rule of the document, with its text: sections (`601.`) and
/// entries (`601.2`, `601.2g`).
fn parse_rules(text: &str) -> Vec<(String, String)> {
    let mut rules = Vec::new();
    let mut seen = BTreeSet::new();
    // The table of contents lists sections too; keep the first occurrence
    // (contents) for sections and the body for entries. Either way the id set
    // is what matters.
    for line in text.lines() {
        let Some(id) = rule_id_at_line_start(line) else {
            continue;
        };
        if seen.insert(id.clone()) {
            let text = line[id.len()..].trim_start_matches(['.', ' ']).to_string();
            rules.push((id, text));
        }
    }
    rules
}

fn rule_id_at_line_start(line: &str) -> Option<String> {
    let b = line.as_bytes();
    if b.len() < 4 || !b[..3].iter().all(u8::is_ascii_digit) {
        return None;
    }
    let mut i = 3;
    if b[i] == b' ' {
        return None;
    }
    if b[i] != b'.' {
        return None;
    }
    i += 1;
    if i < b.len() && b[i] == b' ' {
        return Some(line[..3].to_string()); // "601. Casting Spells"
    }
    let start = i;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    if i == start {
        return None;
    }
    if i < b.len() && b[i].is_ascii_lowercase() {
        i += 1;
    }
    match b.get(i) {
        Some(b'.') | Some(b' ') => Some(line[..i].to_string()),
        _ => None,
    }
}

/// Rules listed in `rules/SKIPPED.md`: every rule-number-shaped token
/// (including bare section numbers such as `601`) on a bullet line, before
/// the line's ` — ` reason.
fn skipped_rules() -> BTreeSet<String> {
    let text = std::fs::read_to_string("rules/SKIPPED.md").unwrap_or_default();
    let mut out = BTreeSet::new();
    for line in text.lines() {
        let Some(rest) = line.strip_prefix("- ") else {
            continue;
        };
        let ids = rest.split(" — ").next().unwrap_or("");
        for token in ids.split(|c: char| !(c.is_ascii_alphanumeric() || c == '.')) {
            let token = token.trim_end_matches('.');
            if rule_id_at_line_start(&format!("{token} ")).is_some()
                || (token.len() == 3 && token.bytes().all(|b| b.is_ascii_digit()))
            {
                out.insert(token.to_string());
            }
        }
    }
    out
}

/// Every crate's source directory: the facade's `src/` and each
/// `src/` of a package under `crates/` (the card store's shards, under
/// `crates/cards/sets/`, too), but the tests' (`crates/testing`,
/// `crates/words`) and the card store's build support (`crates/cards/build`, tooling).
fn source_dirs() -> Vec<std::path::PathBuf> {
    fn packages(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
        if ["crates/testing", "crates/words", "crates/cards/build"]
            .iter()
            .any(|d| dir.ends_with(d))
        {
            return;
        }
        if dir.join("Cargo.toml").is_file() && dir.join("src").is_dir() {
            out.push(dir.join("src"));
        }
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() && !path.ends_with("src") {
                packages(&path, out);
            }
        }
    }
    let mut crates = vec![];
    packages(Path::new("crates"), &mut crates);
    crates.sort();
    let mut dirs = vec![Path::new("src").to_path_buf()];
    dirs.extend(crates);
    dirs
}

fn source_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            source_files(&path, out);
        } else if path.file_name().is_some_and(|n| n == "blocked.rs") {
            // A set's blocked cards name the rules they're waiting for,
            // which aren't implemented yet.
            continue;
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// Rule-number-shaped tokens in the source: `601.2g`, `510.1c`, `704`.
fn citations(src: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let b = src.as_bytes();
    let mut i = 0;
    while i + 3 <= b.len() {
        let boundary =
            i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'.' || b[i - 1] == b'_');
        if boundary && b[i..i + 3].iter().all(u8::is_ascii_digit) {
            let mut j = i + 3;
            if j < b.len() && b[j] == b'.' && j + 1 < b.len() && b[j + 1].is_ascii_digit() {
                j += 1;
                while j < b.len() && b[j].is_ascii_digit() {
                    j += 1;
                }
                if j < b.len()
                    && b[j].is_ascii_lowercase()
                    && !(j + 1 < b.len() && b[j + 1].is_ascii_alphanumeric())
                {
                    j += 1;
                }
                out.insert(src[i..j].to_string());
                // "rules 510.1c-d": expand the letter range.
                if j + 2 <= b.len()
                    && b[j - 1].is_ascii_lowercase()
                    && b[j] == b'-'
                    && j + 1 < b.len()
                    && b[j + 1].is_ascii_lowercase()
                    // "603.2h-style" is a word, not a range.
                    && !b.get(j + 2).is_some_and(u8::is_ascii_alphanumeric)
                {
                    let base = &src[i..j - 1];
                    // Subrule letters skip "l" and "o" (see the rules' introduction).
                    for c in (b[j - 1]..=b[j + 1]).filter(|c| *c != b'l' && *c != b'o') {
                        out.insert(format!("{base}{}", c as char));
                    }
                }
                i = j;
                continue;
            }
        }
        i += 1;
    }
    out
}

/// The text of each `#[test]` function in `crates/testing/tests/engine/rules_*.rs` that
/// can name a rule: the comment lines directly above it, the comments in
/// its body, and its name with `601_2g` read as `601.2g`.
fn tested_rules() -> BTreeSet<String> {
    let mut files: Vec<_> = std::fs::read_dir("crates/testing/tests/engine")
        .expect("crates/testing/tests/engine")
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("rules_") && n.ends_with(".rs"))
        })
        .collect();
    files.sort();
    let mut out = BTreeSet::new();
    for f in files {
        let src = std::fs::read_to_string(&f).unwrap();
        let lines: Vec<&str> = src.lines().collect();
        for (at, line) in lines.iter().enumerate() {
            if line.trim() != "#[test]" {
                continue;
            }
            let mut text = String::new();
            // Comments and attributes directly above the test.
            let mut k = at;
            while k > 0 {
                let above = lines[k - 1].trim_start();
                if above.starts_with("//") || above.starts_with("#[") {
                    k -= 1;
                } else {
                    break;
                }
            }
            // The test itself, up to its closing brace (rustfmt puts it alone
            // at column 0).
            let mut end = at + 1;
            while end < lines.len() && lines[end] != "}" {
                end += 1;
            }
            for l in &lines[k..end.min(lines.len())] {
                if let Some(pos) = l.find("//") {
                    text.push_str(&l[pos + 2..]);
                    text.push('\n');
                }
                if let Some(rest) = l.trim_start().strip_prefix("fn ") {
                    let name: String = rest
                        .chars()
                        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                        .collect();
                    text.push_str(&test_name_as_text(&name));
                    text.push('\n');
                }
            }
            out.extend(citations(&text));
        }
    }
    out
}

/// A test's name as text a citation can be read from: `rule_601_2g_x`
/// becomes `rule 601.2g x`.
fn test_name_as_text(name: &str) -> String {
    let b = name.as_bytes();
    let mut out = String::new();
    for (i, c) in name.char_indices() {
        if c != '_' {
            out.push(c);
            continue;
        }
        // "_" between a three-digit section and a rule number is the dot.
        let section = i >= 3
            && b[i - 3..i].iter().all(u8::is_ascii_digit)
            && (i == 3 || !b[i - 4].is_ascii_alphanumeric());
        let number_follows = b.get(i + 1).is_some_and(u8::is_ascii_digit);
        out.push(if section && number_follows { '.' } else { ' ' });
    }
    out
}

/// What the card data uses, to decide which rules are in scope.
struct SetUsage {
    keywords: BTreeSet<String>,
    types: BTreeSet<String>,
    /// Scryfall card layouts ("adventure", "prepare", ...).
    layouts: BTreeSet<String>,
    oracle: String,
}

fn set_usage() -> SetUsage {
    let cards: Vec<serde_json::Value> = std::fs::read_dir("data/sets")
        .expect("data/sets")
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .flat_map(|p| {
            serde_json::from_str::<Vec<serde_json::Value>>(&std::fs::read_to_string(p).unwrap())
                .unwrap()
        })
        .collect();
    let mut keywords = BTreeSet::new();
    let mut types = BTreeSet::new();
    let mut layouts = BTreeSet::new();
    let mut oracle = String::new();
    for c in &cards {
        if let Some(layout) = c["layout"].as_str() {
            layouts.insert(layout.to_string());
        }
        for k in c["keywords"].as_array().into_iter().flatten() {
            keywords.insert(k.as_str().unwrap().to_lowercase());
        }
        let type_line = c["type_line"].as_str().unwrap_or("");
        for word in type_line
            .split(" — ")
            .next()
            .unwrap_or("")
            .split_whitespace()
        {
            types.insert(word.to_string());
        }
        // A card's text naming itself ("Clash of Elements deals 2 damage")
        // doesn't use a keyword that happens to be in the name (rule 201.4).
        let mut text = c["oracle_text"].as_str().unwrap_or("").to_string();
        for name in c["name"].as_str().unwrap_or("").split(" // ") {
            text = text.replace(name, "CARDNAME");
        }
        oracle.push_str(&text.to_lowercase());
        oracle.push('\n');
    }
    SetUsage {
        keywords,
        types,
        layouts,
        oracle,
    }
}

fn contains_word(text: &str, word: &str) -> bool {
    let b = text.as_bytes();
    let mut from = 0;
    while let Some(pos) = text[from..].find(word) {
        let start = from + pos;
        let end = start + word.len();
        let before_ok = start == 0 || !b[start - 1].is_ascii_alphanumeric();
        let after_ok = end >= b.len() || !b[end].is_ascii_alphanumeric();
        if before_ok && after_ok {
            return true;
        }
        from = end;
    }
    false
}

/// Mechanics and formats outside the core scope. A rule whose text mentions
/// one of these (as a whole word, case-insensitively) is excluded even inside
/// an in-scope section, unless the cards we implement use the term.
const OUT_OF_SCOPE_TERMS: &[&str] = &[
    "multiplayer",
    "two-headed giant",
    "commander",
    "archenemy",
    "planechase",
    "vanguard",
    "conspiracy",
    "conspiracies",
    "shared team turns",
    "limited range of influence",
    "phasing",
    "phase out",
    "phases out",
    "phased out",
    "phased-out",
    "battles",
    "siege",
    "saga",
    "sagas",
    "dungeon",
    "dungeons",
    "role",
    "roles",
    "space sculptor",
    "day or night",
    "daybound",
    "nightbound",
    "attraction",
    "attractions",
    "planeswalks",
    "planeswalking",
    "sticker",
    "stickers",
    "mutate",
    "mutating",
    "mutated",
    "meld",
    "melds",
    "morph",
    "manifest",
    "disguise",
    "cloak",
    "ante",
    "subgame",
    "split card",
    "split cards",
    "flip card",
    "flip cards",
    "double-faced",
    "transform",
    "transforms",
    "adventure",
    "adventurer",
    "leveler",
    "level up",
    "substitute card",
    "prototype",
    "companion",
    "contraption",
    "fortification",
    "fortifications",
    "monarch",
    "initiative",
    "energy",
    "emblem",
    "emblems",
    "poison",
    "venture",
    "class",
    "omen",
    "case",
    "cases",
    "ring tempts",
    "bend",
    "gift",
    "offspring",
    "impending",
    "station",
    "saddle",
    "crew",
    "vehicle",
    "vehicles",
];

fn mentions_out_of_scope(terms: &[String], usage: &SetUsage) -> bool {
    // Adventurer cards say "Adventure" only in their type line.
    let used = |term: &str| {
        contains_word(&usage.oracle, term)
            || (term.starts_with("adventure") && usage.layouts.contains("adventure"))
    };
    terms.iter().any(|term| !used(term))
}

/// Is a section (e.g. "702") or a subsection ("702.33") in scope?
fn in_scope(rule: &str, section_title: &str, usage: &SetUsage) -> bool {
    let section: u32 = rule[..3].parse().unwrap();
    let uses = |w: &str| contains_word(&usage.oracle, w);
    match section {
        100..=122 => section != 114 || uses("emblem"),
        123 => false, // stickers
        200..=209 => !matches!(section, 203 | 206),
        210..=213 => false, // battles, vanguard, non-game text
        300..=307 => true,
        308 => usage.types.contains("Kindred"),
        309..=315 => false, // dungeons, battles, planes, phenomena, vanguards, schemes, conspiracies
        400..=406 => true,
        407 => false, // ante
        408 => uses("emblem") || uses("commander"),
        500..=514 => true,
        600..=616 => true,
        700 | 703 | 704 => true,
        701 => {
            // Keyword actions: in scope if the verb appears in oracle text.
            let verb = section_title
                .split_whitespace()
                .next()
                .unwrap_or("")
                .to_lowercase();
            verb.is_empty() || uses(&verb)
        }
        702 => {
            // Keyword abilities: in scope if any card in the data has the keyword.
            let title = section_title.to_lowercase();
            title.is_empty() || usage.keywords.contains(&title)
        }
        705 => uses("coin"),
        706 => {
            uses("d20")
                || uses("d6")
                || usage.oracle.contains("roll a")
                || usage.oracle.contains("roll two")
        }
        707 => uses("copy"),
        708 => {
            uses("morph")
                || uses("manifest")
                || uses("disguise")
                || uses("cloak")
                || uses("turn it face up")
        }
        710 => usage.layouts.contains("flip"),
        712 => usage.oracle.contains("transform"),
        713 => uses("meld"),
        715 => uses("saga"),
        716 => usage.layouts.contains("adventure"),
        717 => uses("class"),
        _ => false,
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let show_all = args.iter().any(|a| a == "--all");
    let tested_mode = args.iter().any(|a| a == "--tested");
    // With --tested, the goal post is tested or skipped, so SKIPPED.md counts.
    if args.iter().any(|a| a == "--write-index") {
        write_index(&rules_document().expect("the rules document in rules/ (see the top)"));
        return;
    }
    let with_skipped = tested_mode || args.iter().any(|a| a == "--with-skipped");
    let args: Vec<String> = args
        .into_iter()
        .filter(|a| a != "--with-skipped" && a != "--tested")
        .collect();
    let rules = read_index();
    let usage = set_usage();
    // Subsection titles ("702.33. Kicker") decide scope for 701/702 entries.
    let subsection_title = |id: &str| -> String {
        if id.len() <= 3 {
            return String::new();
        }
        let digits: String = id[4..].chars().take_while(|c| c.is_ascii_digit()).collect();
        let key = format!("{}.{digits}", &id[..3]);
        rules
            .iter()
            .find(|r| r.id == key)
            .map(|r| r.title.clone())
            .unwrap_or_default()
    };
    let scoped: BTreeSet<&str> = rules
        .iter()
        .filter(|r| {
            in_scope(&r.id, &subsection_title(&r.id), &usage)
                && !mentions_out_of_scope(&r.terms, &usage)
        })
        .map(|r| r.id.as_str())
        .collect();
    let ids: BTreeSet<&str> = rules.iter().map(|r| r.id.as_str()).collect();
    let mut files = Vec::new();
    for dir in source_dirs() {
        source_files(&dir, &mut files);
    }
    let mut cited = BTreeSet::new();
    for f in &files {
        cited.extend(citations(&std::fs::read_to_string(f).unwrap()));
    }
    let covered: BTreeSet<&str> = cited
        .iter()
        .map(String::as_str)
        .filter(|c| ids.contains(c))
        .collect();
    let tested_names = tested_rules();
    let tested: BTreeSet<&str> = tested_names
        .iter()
        .map(String::as_str)
        .filter(|c| ids.contains(c))
        .collect();
    // The measure: cited in the source, or with --tested named by a test.
    let measured = if tested_mode { &tested } else { &covered };
    let skipped = skipped_rules();
    // With --with-skipped, a rule is accounted for when it's measured or
    // listed in rules/SKIPPED.md.
    let accounted: BTreeSet<&str> = if with_skipped {
        measured
            .iter()
            .copied()
            .chain(
                skipped
                    .iter()
                    .map(String::as_str)
                    .filter(|r| ids.contains(r)),
            )
            .collect()
    } else {
        measured.clone()
    };

    if args.first().map(String::as_str) == Some("--bogus") {
        let named = if tested_mode { &tested_names } else { &cited };
        for c in named.iter().filter(|c| !ids.contains(c.as_str())) {
            println!("{c}");
        }
        return;
    }
    if args.first().map(String::as_str) == Some("--missing") {
        let prefix = args.get(1).map(String::as_str).unwrap_or("");
        let words: BTreeMap<String, String> = rules_document()
            .map(|d| parse_rules(&d).into_iter().collect())
            .unwrap_or_default();
        for r in rules.iter().filter(|r| {
            r.id.starts_with(prefix)
                && scoped.contains(r.id.as_str())
                && !accounted.contains(r.id.as_str())
        }) {
            let text = words.get(&r.id).unwrap_or(&r.title);
            let text: String = text.chars().take(110).collect();
            println!("{:<8} {text}", r.id);
        }
        return;
    }

    // Summary grouped by hundreds and by section.
    let mut by_section: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for r in &rules {
        if !show_all && !scoped.contains(r.id.as_str()) {
            continue;
        }
        let section = &r.id[..3];
        let e = by_section.entry(section).or_insert((0, 0));
        e.0 += 1;
        if accounted.contains(r.id.as_str()) {
            e.1 += 1;
        }
    }
    let in_scope_covered = covered.iter().filter(|c| scoped.contains(*c)).count();
    if tested_mode {
        let in_scope_tested = tested.iter().filter(|c| scoped.contains(*c)).count();
        let in_scope_accounted = accounted.iter().filter(|c| scoped.contains(*c)).count();
        println!(
            "Core rules in scope: {} of {} named by a rules_* test ({:.1}%); {} cited in the source ({:.1}%)",
            in_scope_tested,
            scoped.len(),
            100.0 * in_scope_tested as f64 / scoped.len() as f64,
            in_scope_covered,
            100.0 * in_scope_covered as f64 / scoped.len() as f64,
        );
        println!(
            "Tested or intentionally skipped (rules/SKIPPED.md): {} of {} ({:.1}%)",
            in_scope_accounted,
            scoped.len(),
            100.0 * in_scope_accounted as f64 / scoped.len() as f64,
        );
        println!(
            "Neither tested nor skipped: {} (target 0; list them with --missing <section> --tested)",
            scoped.len() - in_scope_accounted
        );
        let unknown = tested_names
            .iter()
            .filter(|c| !ids.contains(c.as_str()))
            .count();
        if unknown > 0 {
            println!(
                "{unknown} rule number(s) named by tests don't match any rule; run with --bogus --tested"
            );
        }
        println!();
        // Per section: tested / in scope, and how many are cited.
        let mut rows: BTreeMap<&str, (usize, usize, usize)> = BTreeMap::new();
        for r in &rules {
            if !show_all && !scoped.contains(r.id.as_str()) {
                continue;
            }
            let e = rows.entry(&r.id[..3]).or_insert((0, 0, 0));
            e.0 += 1;
            if tested.contains(r.id.as_str()) {
                e.1 += 1;
            }
            if covered.contains(r.id.as_str()) {
                e.2 += 1;
            }
        }
        let mut current = "";
        for (section, (total, t, c)) in &rows {
            let group = &section[..1];
            if group != current {
                current = group;
                let (gt, gtt, gc) = rows
                    .iter()
                    .filter(|(s, _)| s.starts_with(group))
                    .fold((0, 0, 0), |a, (_, v)| (a.0 + v.0, a.1 + v.1, a.2 + v.2));
                println!("--- {group}00s: tested {gtt}/{gt}, cited {gc}/{gt}");
            }
            let title = rules
                .iter()
                .find(|r| r.id == *section)
                .map(|r| r.title.as_str())
                .unwrap_or("");
            let filled = t * 20 / total.max(&1);
            let bar: String = std::iter::repeat_n('#', filled)
                .chain(std::iter::repeat_n('.', 20 - filled))
                .collect();
            println!("{section} {bar} tested {t:>3}/{total:<3} cited {c:>3}  {title}");
        }
        return;
    }
    println!(
        "Core rules in scope: {} of {} cited in the source ({:.1}%)   [all rules: {} of {}]",
        in_scope_covered,
        scoped.len(),
        100.0 * in_scope_covered as f64 / scoped.len() as f64,
        covered.len(),
        rules.len()
    );
    if with_skipped {
        let in_scope_accounted = accounted.iter().filter(|c| scoped.contains(*c)).count();
        println!(
            "Cited or intentionally skipped (rules/SKIPPED.md): {} of {} ({:.1}%)",
            in_scope_accounted,
            scoped.len(),
            100.0 * in_scope_accounted as f64 / scoped.len() as f64,
        );
        println!(
            "Neither cited nor skipped: {} (target 0; list them with --missing <section> --with-skipped)",
            scoped.len() - in_scope_accounted
        );
        let unknown: Vec<&String> = skipped
            .iter()
            .filter(|r| !ids.contains(r.as_str()))
            .collect();
        if !unknown.is_empty() {
            println!("SKIPPED.md lists rule numbers that don't exist: {unknown:?}");
        }
        let both: Vec<&String> = skipped
            .iter()
            .filter(|r| covered.contains(r.as_str()))
            .collect();
        if !both.is_empty() {
            println!("SKIPPED.md lists rules that are now cited (remove them): {both:?}");
        }
    }
    let bogus = cited.iter().filter(|c| !ids.contains(c.as_str())).count();
    if bogus > 0 {
        println!("{bogus} citation(s) don't match any rule; run with --bogus");
    }
    println!();
    let mut current = "";
    for (section, (total, done)) in &by_section {
        let group = &section[..1];
        if group != current {
            current = group;
            println!("--- {group}00s");
        }
        let title = rules
            .iter()
            .find(|r| r.id == *section)
            .map(|r| r.title.as_str())
            .unwrap_or("");
        let filled = done * 20 / total.max(&1);
        let bar: String = std::iter::repeat_n('#', filled)
            .chain(std::iter::repeat_n('.', 20 - filled))
            .collect();
        println!("{section} {bar} {done:>3}/{total:<3} {title}");
    }
}
