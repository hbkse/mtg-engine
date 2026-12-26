//! Solves lethal puzzles exactly (`mtg_engine_solver`):
//!
//! ```text
//! cargo run --release -p mtg-engine-solver --features jemalloc --example solve -- <puzzle.json>... [options]
//!   --secs N      time limit per puzzle (default 60)
//!   --nodes N     node limit per puzzle
//!   --first       stop at the first win (only "is there a win"): half of
//!                 the time each worker hunts for one, by playing game after
//!                 game; with --no-hunters all of it goes to a proof
//!   --hunt        only hunt, until the first win: finds more in positions
//!                 too big to search, and proves nothing
//!   --seed N      hunt by other games (default 0): what one run misses
//!                 another may find
//!   --replay      only replay each stored solution by the replay rule
//!   --check-queries  check each stored step is offered by the client queries
//!                 (`offered::not_offered`: all a client offers)
//!   --tightness   whether the puzzle is tight: solved again one step
//!                 harder (the opponent at one more life; for a poison
//!                 win one fewer poison counter, for a mill win one more
//!                 card in their library), each until the first win: a
//!                 proven no-win there is tight; a win is slack, and the
//!                 position is made harder until no win is found (the
//!                 highest winnable is reported)
//!   --lines N     winning lines (signatures) to print per puzzle (default 10)
//!   --threads N   worker threads sharing the search (default 1); of
//!                 several, every third from the second hunts for wins
//!                 first
//!   --without T   leave out every move whose words contain T (may be given
//!                 more than once): no win, exhaustively, proves that every
//!                 win makes such a move
//!   --check-merges N  of the times a position is met again through a state
//!                 that differs, play one in N forward and compare
//!                 (`position`); --dump-merges DIR writes wrong pairs there
//!   --all-steps   search every step in full (`Options::all_steps`)
//!   --no-hunters  every worker searches exhaustively
//!   --inline      one worker on the main thread, no clock read without
//!                 --secs (as a wasm build runs it; give --nodes)
//!   --table-mb N  the transposition table's memory (default 1024; never
//!                 more than a quarter of the memory available)
//!   --summary     one line per puzzle, then the totals
//!   --json        one JSON object per puzzle (win, exhaustive, gaps, the
//!                 winning lines, stored solutions found, unused hand cards)
//! ```

use std::time::Duration;

use mtg_engine_solver::canon::key;
use mtg_engine_solver::play::{OPP, YOU, outcome, replay};
use mtg_engine_solver::search::line_signature;
use mtg_engine_solver::{Options, Outcome, Puzzle, Search, WinKind};

/// A state as JSON with the order of things done at once left out (the
/// history's order and grouping, the order of lists of ids recorded with
/// an object): to compare a stored step with a generated one.
fn loose(s: &mtg_engine_core::GameState) -> String {
    let mut v = serde_json::to_value(s).unwrap_or_default();
    fn sort_lists(v: &mut serde_json::Value) {
        match v {
            serde_json::Value::Array(a) => {
                for x in a.iter_mut() {
                    sort_lists(x);
                }
                a.sort_by_key(|x| x.to_string());
            }
            serde_json::Value::Object(m) => {
                for (_, x) in m.iter_mut() {
                    sort_lists(x);
                }
            }
            _ => {}
        }
    }
    if let Some(m) = v.as_object_mut() {
        m.remove("log");
        m.remove("next_object_id");
        m.remove("next_timestamp");
        if let Some(h) = m.get_mut("history").and_then(|h| h.as_object_mut()) {
            h.remove("group");
            h.remove("group_start");
        }
    }
    sort_lists(&mut v);
    v.to_string()
}

fn diff(path: &str, a: &serde_json::Value, b: &serde_json::Value, out: &mut Vec<String>) {
    if out.len() > 6 || a == b {
        return;
    }
    match (a, b) {
        (serde_json::Value::Object(x), serde_json::Value::Object(y)) => {
            for k in x.keys().chain(y.keys()) {
                if k == "log" || k == "next_object_id" || k == "next_timestamp" {
                    continue;
                }
                diff(
                    &format!("{path}.{k}"),
                    x.get(k).unwrap_or(&serde_json::Value::Null),
                    y.get(k).unwrap_or(&serde_json::Value::Null),
                    out,
                );
            }
        }
        (serde_json::Value::Array(x), serde_json::Value::Array(y)) if x.len() == y.len() => {
            for (i, (p, q)) in x.iter().zip(y).enumerate() {
                diff(&format!("{path}[{i}]"), p, q, out);
            }
        }
        _ => {
            let p = path.to_string();
            if !out.contains(&p) {
                out.push(p);
            }
        }
    }
}

/// A signature without the steps, the empty attack left out, sorted.
fn stepless(sig: &[String]) -> Vec<String> {
    let mut v: Vec<String> = sig
        .iter()
        .map(|w| {
            w.split_once(": ")
                .map_or(w.clone(), |(_, rest)| rest.to_string())
        })
        .filter(|w| w != "attack with nothing")
        .collect();
    v.sort();
    v
}

/// Whether multiset `big` contains every element of multiset `small`.
fn contains_all(big: &[String], small: &[String]) -> bool {
    let mut rest: Vec<&String> = big.iter().collect();
    for x in small {
        match rest.iter().position(|y| *y == x) {
            Some(i) => {
                rest.remove(i);
            }
            None => return false,
        }
    }
    true
}

/// The memory available now (Linux: `MemAvailable`), in bytes.
fn available_memory() -> Option<usize> {
    let text = std::fs::read_to_string("/proc/meminfo").ok()?;
    let line = text.lines().find(|l| l.starts_with("MemAvailable:"))?;
    let kb: usize = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kb * 1024)
}

/// The table's budget: `--table-mb` (default 1024 MB), never more than a
/// quarter of the memory available.
fn table_bytes(args: &[String]) -> usize {
    let mb: usize = arg(args, "--table-mb").map_or(1024, |s| s.parse().expect("--table-mb N"));
    let want = mb << 20;
    match available_memory() {
        Some(avail) => want.min(avail / 4),
        None => want,
    }
}

fn arg(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

/// Solves `p` (from its settled start) until the first win: (win,
/// exhaustive), or `None` if its start doesn't settle.
fn probe(p: &Puzzle, opts: &Options) -> Option<(bool, bool)> {
    let start = p.start().ok()?;
    let r = Search::new(
        start,
        Options {
            first_win: true,
            ..opts.clone()
        },
    )
    .run();
    Some((r.win, r.exhaustive))
}

/// The opponent's measure the kinds of win make harder: life, poison
/// counters (one fewer is harder), library size.
fn measure(p: &Puzzle, kind: WinKind) -> i64 {
    let opp = p.state.player(OPP);
    match kind {
        WinKind::Life => i64::from(opp.life),
        WinKind::Poison => i64::from(opp.poison()),
        WinKind::Mill => opp.library.len() as i64,
        WinKind::Other => 0,
    }
}

/// `--tightness`: the puzzle solved again one step harder, and further
/// while it still wins: a JSON object.
fn tightness(puzzle: &Puzzle, opts: &Options) -> serde_json::Value {
    let kinds = puzzle.win_kinds();
    let kind_names: Vec<String> = kinds.iter().map(|k| format!("{k:?}")).collect();
    let at: Vec<i64> = kinds.iter().map(|k| measure(puzzle, *k)).collect();
    let mut probes = vec![];
    let mut run = |k: u32| -> Option<(bool, bool)> {
        let harder = puzzle.harder(&kinds, k)?;
        let r = probe(&harder, opts);
        if let Some((win, exhaustive)) = r {
            probes.push(serde_json::json!({"harder_by": k, "win": win, "exhaustive": exhaustive}));
        }
        r
    };
    if kinds.is_empty() || kinds.contains(&WinKind::Other) {
        return serde_json::json!({"kinds": kind_names, "verdict": "n/a"});
    }
    let Some((win, exhaustive)) = run(1) else {
        return serde_json::json!({"kinds": kind_names, "at": at, "verdict": "n/a"});
    };
    if !win {
        return serde_json::json!({
            "kinds": kind_names,
            "at": at,
            "verdict": if exhaustive { "tight" } else { "unproven" },
            "probes": probes,
        });
    }
    // Slack: the highest k found winnable, by doubling, then halving the
    // gap to the lowest found not winnable.
    let mut lo = 1u32;
    let mut hi: Option<(u32, bool)> = None;
    let mut k = 2u32;
    while k <= 64 {
        match run(k) {
            Some((true, _)) => {
                lo = k;
                k *= 2;
            }
            Some((false, exhaustive)) => {
                hi = Some((k, exhaustive));
                break;
            }
            None => break,
        }
    }
    while let Some((h, _)) = hi
        && h - lo > 1
    {
        let mid = lo + (h - lo) / 2;
        match run(mid) {
            Some((true, _)) => lo = mid,
            Some((false, exhaustive)) => hi = Some((mid, exhaustive)),
            None => break,
        }
    }
    serde_json::json!({
        "kinds": kind_names,
        "at": at,
        "verdict": "slack",
        "winnable_harder_by": lo,
        "next_harder": hi.map(|(h, exhaustive)| serde_json::json!({"harder_by": h, "proof": exhaustive})),
        "probes": probes,
    })
}

#[derive(Default)]
struct Totals {
    puzzles: u32,
    load_failed: u32,
    exhaustive: u32,
    win: u32,
    no_win: u32,
    stored_found: u32,
    stored_missing: u32,
    other_wins: u32,
    timed_out: u32,
    with_gaps: u32,
    not_offered: u32,
    nodes: u64,
    secs: f64,
}

fn main() {
    // Links the card store, so saved states find their cards.
    let _ = mtg_engine::cards::compiled_cards();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let replay_only = args.iter().any(|a| a == "--replay");
    let summary = args.iter().any(|a| a == "--summary");
    let secs: f64 = arg(&args, "--secs").map_or(60.0, |s| s.parse().expect("--secs N"));
    let nodes: u64 = arg(&args, "--nodes").map_or(u64::MAX, |s| s.parse().expect("--nodes N"));
    let lines: usize = arg(&args, "--lines").map_or(10, |s| s.parse().expect("--lines N"));
    let hunt = args.iter().any(|a| a == "--hunt");
    let first = hunt || args.iter().any(|a| a == "--first");
    let threads: usize = arg(&args, "--threads").map_or(1, |s| s.parse().expect("--threads N"));
    let without: Vec<String> = args
        .windows(2)
        .filter(|w| w[0] == "--without")
        .map(|w| w[1].clone())
        .collect();
    let mut skip_next = false;
    let mut files = vec![];
    for a in &args {
        if skip_next {
            skip_next = false;
            continue;
        }
        if matches!(
            a.as_str(),
            "--secs"
                | "--nodes"
                | "--lines"
                | "--moves-at"
                | "--threads"
                | "--table-mb"
                | "--without"
                | "--check-merges"
                | "--dump-merges"
        ) {
            skip_next = true;
            continue;
        }
        if !a.starts_with("--") {
            files.push(a.clone());
        }
    }
    let mut t = Totals::default();
    for file in files {
        let text = std::fs::read_to_string(&file).expect("readable");
        t.puzzles += 1;
        let short = std::path::Path::new(&file)
            .file_stem()
            .map_or(file.clone(), |s| s.to_string_lossy().to_string());
        let puzzle = match Puzzle::from_json(&text) {
            Ok(p) => p,
            Err(e) => {
                println!("{short}: LOAD FAILED: {e}");
                t.load_failed += 1;
                continue;
            }
        };
        let start = match puzzle.start() {
            Ok(s) => s,
            Err(e) => {
                println!("{short}: the start doesn't settle: {e:?}");
                t.load_failed += 1;
                continue;
            }
        };
        if let Some(at) = arg(&args, "--moves-at") {
            // The moves generated before stored step `at` (1-based) of the
            // first solution.
            let at: usize = at.parse().expect("--moves-at N");
            let line = &puzzle.solutions[0];
            let mut s = start.clone();
            for st in &line[..at - 1] {
                if let Ok(mtg_engine_solver::After::State(n)) =
                    mtg_engine_solver::play::play_step(&s, st)
                {
                    s = *n;
                }
            }
            let mut gaps = mtg_engine_solver::gaps::Gaps::default();
            let ctx = mtg_engine_solver::moves::Context::of(&start);
            for m in mtg_engine_solver::moves::moves(&s, &ctx, &mut gaps) {
                println!(
                    "  {}",
                    mtg_engine_solver::describe::describe(&s, &m.action)
                        .unwrap_or_else(|| "pass".into())
                );
                if args.iter().any(|a| a == "--verbose") {
                    println!(
                        "    {}",
                        serde_json::to_string(&m.action).unwrap_or_default()
                    );
                }
            }
            println!("  gaps: {:?}", gaps.0);
            println!(
                "  stored: {}",
                serde_json::to_string(&line[at - 1]).unwrap_or_default()
            );
            continue;
        }
        if args.iter().any(|a| a == "--check-queries") {
            // Each stored step must be offered by the client queries
            // (`offered::not_offered`): a client offers nothing else.
            let mut offered = 0;
            for (i, line) in puzzle.solutions.iter().enumerate() {
                let mut s = start.clone();
                for (j, st) in line.iter().enumerate() {
                    if let mtg_engine_solver::LineStep::Action(a) = st {
                        match mtg_engine_solver::offered::not_offered(&s, a) {
                            None => offered += 1,
                            Some(why) => {
                                t.not_offered += 1;
                                println!(
                                    "{short}: solution {} step {}: NOT OFFERED: {why}",
                                    i + 1,
                                    j + 1
                                );
                            }
                        }
                    }
                    match mtg_engine_solver::play::play_step(&s, st) {
                        Ok(mtg_engine_solver::After::State(n)) => s = *n,
                        _ => break,
                    }
                }
            }
            println!("{short}: {offered} steps offered by the queries");
            continue;
        }
        if args.iter().any(|a| a == "--check-moves") {
            // Each stored step must be among the moves generated (the state
            // it leads to is a successor's).
            let probe = Search::new(start.clone(), Options::default());
            let mut checked_exact = 0;
            let mut checked_loose = 0;
            for (i, line) in puzzle.solutions.iter().enumerate() {
                let mut s = start.clone();
                let mut j = 0;
                while j < line.len() {
                    // The step and the trigger reorders right after it.
                    let mut end = j + 1;
                    while end < line.len()
                        && matches!(line[end], mtg_engine_solver::LineStep::Order { .. })
                    {
                        end += 1;
                    }
                    let mut target = s.clone();
                    let mut ok = true;
                    for st in &line[j..end] {
                        match mtg_engine_solver::play::play_step(&target, st) {
                            Ok(mtg_engine_solver::After::State(n)) => target = *n,
                            _ => ok = false,
                        }
                    }
                    if !ok {
                        break;
                    }
                    let want = key(&target);
                    let succ = probe.successors(&s);
                    let loose_want = loose(&target);
                    let exact = succ.iter().any(|(_, c)| key(c) == want);
                    let near = exact || succ.iter().any(|(_, c)| loose(c) == loose_want);
                    if exact {
                        checked_exact += 1;
                    } else if near {
                        checked_loose += 1;
                    }
                    if !near {
                        let words = mtg_engine_solver::describe::describe_step(&s, &line[j])
                            .unwrap_or_else(|| "pass".into());
                        println!(
                            "{short}: solution {} step {}: NOT GENERATED: {words} ({} successors)",
                            i + 1,
                            j + 1,
                            succ.len()
                        );
                        if args.iter().any(|a| a == "--verbose") {
                            println!(
                                "    stored: {}",
                                serde_json::to_string(&line[j]).unwrap_or_default()
                            );
                            // The successor described the same way, and how its state differs.
                            let kind = |st: &mtg_engine_solver::LineStep| {
                                serde_json::to_value(st).ok().and_then(|v| {
                                    v.as_object().and_then(|o| o.keys().next().cloned())
                                })
                            };
                            let stored_kind = kind(&line[j]);
                            for (steps, c) in &succ {
                                if kind(&steps[0]) != stored_kind {
                                    continue;
                                }
                                let a = serde_json::to_value(c).unwrap_or_default();
                                let b = serde_json::to_value(&target).unwrap_or_default();
                                let mut diffs = vec![];
                                diff("", &a, &b, &mut diffs);
                                if diffs.len() <= 6 {
                                    println!(
                                        "    near: {} differs at {:?}",
                                        serde_json::to_string(&steps[0]).unwrap_or_default(),
                                        diffs
                                    );
                                }
                            }
                        }
                    }
                    s = target;
                    j = end;
                }
            }
            if !probe.gaps_so_far().is_empty() {
                println!("{short}: gaps: {:?}", probe.gaps_so_far().0);
            }
            println!(
                "{short}: {checked_exact} steps generated exactly, {checked_loose} up to the order within an action"
            );
            continue;
        }
        if args.iter().any(|a| a == "--tightness") {
            let opts = Options {
                time_limit: Duration::from_secs_f64(secs),
                max_nodes: nodes,
                threads,
                hunters: !args.iter().any(|a| a == "--no-hunters"),
                table_bytes: table_bytes(&args),
                ..Options::default()
            };
            let mut v = tightness(&puzzle, &opts);
            v["puzzle"] = short.clone().into();
            if args.iter().any(|a| a == "--json") {
                println!("{v}");
            } else {
                let verdict = v["verdict"].as_str().unwrap_or("?");
                let detail = match verdict {
                    "slack" => format!(
                        ": still winnable {} step(s) harder{}",
                        v["winnable_harder_by"],
                        match v["next_harder"].as_object() {
                            Some(n) => format!(
                                ", no win {} {} step(s) harder",
                                if n["proof"] == true {
                                    "(proof)"
                                } else {
                                    "found"
                                },
                                n["harder_by"]
                            ),
                            None => String::new(),
                        }
                    ),
                    "tight" => ": no win one step harder (proof)".into(),
                    "unproven" => ": no win found one step harder (not a proof)".into(),
                    _ => String::new(),
                };
                println!(
                    "{short}: {} at {}: {}{detail}",
                    v["kinds"], v["at"], verdict
                );
            }
            continue;
        }
        if replay_only {
            for (i, line) in puzzle.solutions.iter().enumerate() {
                match replay(&start, line) {
                    Ok(end) if outcome(&start, &end) == Outcome::Won => {}
                    Ok(end) => println!(
                        "{short}: solution {} ends {:?} (opponent at {})",
                        i + 1,
                        outcome(&start, &end),
                        end.player(OPP).life
                    ),
                    Err((step, why)) => println!(
                        "{short}: solution {} stops at step {}: {why}",
                        i + 1,
                        step + 1
                    ),
                }
            }
            continue;
        }
        let inline = args.iter().any(|a| a == "--inline");
        let opts = Options {
            time_limit: if inline && arg(&args, "--secs").is_none() {
                Duration::MAX
            } else {
                Duration::from_secs_f64(secs)
            },
            max_nodes: nodes,
            first_win: first,
            threads,
            hunters: !args.iter().any(|a| a == "--no-hunters"),
            only_hunt: hunt,
            seed: arg(&args, "--seed").map_or(0, |v| v.parse().expect("--seed N")),
            inline,
            table_bytes: table_bytes(&args),
            without: without.clone(),
            all_steps: args.iter().any(|a| a == "--all-steps"),
            check_merges: arg(&args, "--check-merges")
                .and_then(|v| v.parse().ok())
                .unwrap_or(0),
            ..Options::default()
        };
        let start2 = start.clone();
        let report_r = Search::new(start2, opts).run_keep();
        // The stored solutions: their signatures, and whether the search
        // found each as a win.
        let stored_sigs: Vec<Option<Vec<String>>> = puzzle
            .solutions
            .iter()
            .map(|l| line_signature(&start, l))
            .collect();
        let r = &report_r.report;
        let found: Vec<bool> = stored_sigs
            .iter()
            .map(|sig| {
                sig.as_ref()
                    .is_some_and(|sig| r.signatures.iter().any(|(s, _)| s == sig))
            })
            .collect();
        // The stored lines' states the search settled: each must be a win.
        let mut along_lost = 0;
        for line in &puzzle.solutions {
            let mut s = start.clone();
            for step in line {
                if report_r.known_state(&s) == Some(false) {
                    along_lost += 1;
                }
                match mtg_engine_solver::play::play_step(&s, step) {
                    Ok(mtg_engine_solver::After::State(n)) => s = *n,
                    _ => break,
                }
            }
        }
        // Wins grouped more coarsely: the same actions in other steps (the
        // stored line cast in the second main phase) are timing variants,
        // and a win doing everything another does and more extends it.
        let stored_stepless: Vec<Vec<String>> =
            stored_sigs.iter().flatten().map(|s| stepless(s)).collect();
        let all_stepless: Vec<Vec<String>> =
            r.signatures.iter().map(|(s, _)| stepless(s)).collect();
        let timing_variant = |sig: &Vec<String>| stored_stepless.contains(&stepless(sig));
        let extends = |sig: &Vec<String>| {
            let mine = stepless(sig);
            all_stepless
                .iter()
                .chain(stored_stepless.iter())
                .any(|o| o.len() < mine.len() && contains_all(&mine, o))
        };
        let found_up_to_steps: Vec<bool> = stored_stepless
            .iter()
            .map(|st| all_stepless.contains(st))
            .collect();
        let others: Vec<&(Vec<String>, Vec<String>)> = r
            .signatures
            .iter()
            .filter(|(s, _)| !stored_sigs.iter().any(|x| x.as_ref() == Some(s)))
            .collect();
        let real_others: Vec<&&(Vec<String>, Vec<String>)> = others
            .iter()
            .filter(|(s, _)| !timing_variant(s) && !extends(s))
            .collect();
        t.nodes += r.nodes;
        t.secs += r.elapsed.as_secs_f64();
        if r.exhaustive {
            t.exhaustive += 1;
        }
        if r.win {
            t.win += 1;
        } else {
            t.no_win += 1;
        }
        if found.iter().all(|f| *f) && !found.is_empty() {
            t.stored_found += 1;
        } else {
            t.stored_missing += 1;
        }
        if !real_others.is_empty() {
            t.other_wins += 1;
        }
        if r.truncated.is_some() {
            t.timed_out += 1;
        }
        if !r.gaps.is_empty() || !r.opponent_asked.is_empty() {
            t.with_gaps += 1;
        }
        if let Some(dir) = arg(&args, "--dump-merges") {
            for (i, (a, b)) in r.merges.pairs.iter().enumerate() {
                for (state, which) in [(a, "a"), (b, "b")] {
                    let path = format!("{dir}/{}-{i}{which}.json", short.trim_end_matches(".json"));
                    let text = serde_json::to_string(state).expect("a state");
                    std::fs::write(&path, text).expect("writable");
                }
            }
        }
        let rate = r.nodes as f64 / r.elapsed.as_secs_f64().max(1e-9);
        if args.iter().any(|a| a == "--json") {
            let hand: Vec<String> = start
                .player(YOU)
                .hand
                .iter()
                .filter_map(|id| start.object(*id).map(|o| o.card.name.clone()))
                .collect();
            let v = serde_json::json!({
                "puzzle": short,
                "win": r.win,
                "exhaustive": r.exhaustive,
                "truncated": r.truncated,
                "gaps": r.gaps.0,
                "opponent_asked": r.opponent_asked,
                "nodes": r.nodes,
                "seconds": r.elapsed.as_secs_f64(),
                "table_entries": r.table_entries,
                "table_mb": r.table_bytes >> 20,
                "evicted": r.evicted,
                "evicted_wins": r.evicted_wins,
                "max_depth": r.max_depth,
                "mana_spent_lengths": r.mana_spent_lengths,
                "cycle_cuts": r.cycle_cuts,
                "skipped": r.skipped,
                "widened": r.widened,
                "nodes_since": r.nodes_since,
                "kept": format!("{:?}", r.kept),
                "merges": r.merges,
                "winning_paths": r.winning_paths.to_string(),
                "signatures_truncated": r.signatures_truncated,
                "wins": r.signatures.iter().map(|(sig, line)| serde_json::json!({
                    "stored": stored_sigs.iter().any(|x| x.as_ref() == Some(sig)),
                    "stored_in_other_steps": timing_variant(sig),
                    "extends_another_win": extends(sig),
                    "line": line,
                })).collect::<Vec<_>>(),
                "other_wins": real_others.len(),
                "stored_found": found,
                "stored_found_up_to_steps": found_up_to_steps,
                "hand_cards_in_no_win": hand.iter().filter(|n| !r.cards_in_wins.contains(*n)).collect::<Vec<_>>(),
            });
            println!("{v}");
            continue;
        }
        println!(
            "{short}: {} {} | {} winning signature(s){}, {} winning paths | stored found {}/{}{} | {} nodes ({} since started over {} time(s)), {} applies, {:.1}s, {:.0} nodes/s | table {} states, {} MB, {} evicted ({} wins), depth {}, {} cycle cuts{}{}",
            if r.win { "WIN" } else { "NO WIN" },
            if r.exhaustive {
                "(exhaustive: proof)"
            } else {
                "(NOT a proof)"
            },
            r.signatures.len(),
            if r.signatures_truncated { "+" } else { "" },
            r.winning_paths,
            found.iter().filter(|f| **f).count(),
            found.len(),
            if along_lost > 0 {
                format!(", {along_lost} stored-line states judged lost!")
            } else {
                String::new()
            },
            r.nodes,
            r.nodes_since,
            r.widened,
            r.applies,
            r.elapsed.as_secs_f64(),
            rate,
            r.table_entries,
            r.table_bytes >> 20,
            r.evicted,
            r.evicted_wins,
            r.max_depth,
            r.cycle_cuts,
            if r.merges.met > 0 {
                format!(
                    " | merges: {} met, {} checked, {} WRONG",
                    r.merges.met, r.merges.checked, r.merges.wrong
                )
            } else {
                String::new()
            },
            r.truncated
                .map_or(String::new(), |t| format!(" | TRUNCATED by {t}")),
        );
        if args.iter().any(|a| a == "--profile") {
            for (name, secs, n) in mtg_engine_solver::prof::take() {
                println!("  {name:20} {secs:8.2}s {n:9}");
            }
        }
        if summary {
            if !r.gaps.is_empty() {
                println!(
                    "  gaps: {}",
                    r.gaps
                        .0
                        .iter()
                        .map(|(k, v)| format!("{k} ×{v}"))
                        .collect::<Vec<_>>()
                        .join("; ")
                );
            }
            if !r.opponent_asked.is_empty() {
                println!("  opponent asked: {:?}", r.opponent_asked);
            }
            if !others.is_empty() {
                println!("  OTHER WINS: {}", others.len());
            }
            continue;
        }
        if !r.gaps.is_empty() {
            println!("  not enumerated:");
            for (k, v) in &r.gaps.0 {
                println!("    {k} ×{v}");
            }
        }
        if !r.opponent_asked.is_empty() {
            println!(
                "  opponent asked (lines not followed): {:?}",
                r.opponent_asked
            );
        }
        for (i, sig) in stored_sigs.iter().enumerate() {
            match sig {
                Some(sig) => println!(
                    "  stored solution {} {}: {}",
                    i + 1,
                    if found[i] {
                        "found"
                    } else {
                        "NOT FOUND among the wins"
                    },
                    sig.join(" | ")
                ),
                None => println!("  stored solution {} doesn't replay", i + 1),
            }
        }
        if !others.is_empty() {
            println!(
                "  other winning lines: {}{} new, {} the stored line's actions in other steps, {} doing what another win does and more",
                real_others.len(),
                if r.signatures_truncated { "+" } else { "" },
                others.iter().filter(|(s, _)| timing_variant(s)).count(),
                others
                    .iter()
                    .filter(|(s, _)| !timing_variant(s) && extends(s))
                    .count()
            );
            for (_, line) in real_others.iter().take(lines) {
                println!("    - {}", line.join(" | "));
            }
        }
        // Red herrings: cards in the player's hand at the start that no
        // winning line names.
        let hand: Vec<String> = start
            .player(YOU)
            .hand
            .iter()
            .filter_map(|id| start.object(*id).map(|o| o.card.name.clone()))
            .collect();
        let unused: Vec<&String> = hand
            .iter()
            .filter(|n| !r.cards_in_wins.contains(*n))
            .collect();
        if r.win {
            println!(
                "  hand cards in no winning line{}: {}",
                if r.exhaustive && !r.signatures_truncated {
                    ""
                } else {
                    " (of those found)"
                },
                if unused.is_empty() {
                    "none".to_string()
                } else {
                    unused
                        .iter()
                        .map(|s| s.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                }
            );
        }
    }
    if args.iter().any(|a| a == "--check-queries") {
        println!(
            "\nTOTAL {} puzzles: {} load failures; {} steps not offered by the queries",
            t.puzzles, t.load_failed, t.not_offered
        );
        if t.not_offered > 0 {
            std::process::exit(1);
        }
        return;
    }
    if t.puzzles > 1 && !replay_only && !args.iter().any(|a| a == "--tightness") {
        println!(
            "\nTOTAL {} puzzles: {} load failures; {} exhaustive (proof); {} with a win, {} with none found; stored solution found in {}, missing in {}; {} with other wins; {} truncated; {} with gaps; {} nodes in {:.0}s ({:.0} nodes/s)",
            t.puzzles,
            t.load_failed,
            t.exhaustive,
            t.win,
            t.no_win,
            t.stored_found,
            t.stored_missing,
            t.other_wins,
            t.timed_out,
            t.with_gaps,
            t.nodes,
            t.secs,
            t.nodes as f64 / t.secs.max(1e-9)
        );
    }
}
