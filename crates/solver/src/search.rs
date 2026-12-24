//! The search: depth first over every line from the start, by the replay
//! rule, with a transposition table keyed by the canonical state, run by
//! several workers at once.
//!
//! Each worker searches the whole tree depth first, the first in the order
//! moves are generated, the others each in its own shuffled order, so they
//! spread out; they share one table, so a state any of them finished is
//! never searched again (each state's entry is written once its search is
//! over, and is the same whichever worker wrote it) while its entry is in
//! the table, which is bounded (`table`: an evicted state is searched
//! again). The search ends when the start's entry is written (or at the
//! limits).

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use mtg_engine_core::action::ReplacementOrder;
use mtg_engine_core::{GameAction, GameState};

use crate::play::apply;

use crate::canon::{Key, key_with};
use crate::describe::{cards_named, describe, signature_words};
use crate::gaps::{Gaps, factorial, permutations, permutations_capped, product, product_iter};
use crate::moves::{Context, Move, moves};
use crate::play::{
    After, LineStep, OrderTriggers, Outcome, Refused, YOU, flags, hold_at_deadline,
    order_triggers_in, outcome, past_deadline, resolve_order, settle, trigger_groups,
};
use crate::table::{Edge, Entry, Frozen, Table};

#[derive(Clone, Debug)]
pub struct Options {
    pub time_limit: Duration,
    pub max_nodes: u64,
    /// Stop at the first win (only "is there a win").
    pub first_win: bool,
    /// At most this many distinct winning signatures collected per state.
    pub max_signatures: usize,
    /// Worker threads.
    pub threads: usize,
    /// Of several worker threads, every third from the second on hunts
    /// for wins (by deepening, `Worker::deepen`, or random lines,
    /// `Worker::hunt`, alternately) instead of searching exhaustively.
    pub hunters: bool,
    /// One worker on the calling thread, spawning none (`threads` is then
    /// ignored): for a build without threads, such as wasm, with a node
    /// budget (`max_nodes`) and no time limit (`Duration::MAX`: no clock
    /// is read). Its depth-first search recurses once per step of a line,
    /// so the calling thread needs a stack for the longest line.
    pub inline: bool,
    /// The most memory the transposition table takes (`table`): past it,
    /// states least worth keeping are evicted (searched again if met).
    pub table_bytes: usize,
    /// The longest line searched, in steps: a line that reaches it is cut
    /// there (a gap, so no proof). A loop whose every turn changes the
    /// state (the history grows) never repeats a state, so the cycle check
    /// can't cut it: without a bound its line, and the memory the search
    /// holds along it, would grow for ever.
    pub max_depth: usize,
    /// Moves left out of the search: those whose words (`describe`) contain
    /// one of these. A search that ends without a win is then a proof that
    /// every win makes such a move.
    pub without: Vec<String>,
}

/// The search's clock: none when there's no time limit (a build without
/// one, such as wasm, never reads it).
#[derive(Clone, Copy, Debug)]
struct Clock(Option<Instant>);

impl Clock {
    fn start(limit: Duration) -> Clock {
        Clock((limit != Duration::MAX).then(Instant::now))
    }
    fn elapsed(&self) -> Duration {
        self.0.map(|t| t.elapsed()).unwrap_or_default()
    }
}

/// The default longest line: five times the longest stored solution of the
/// drafts (39 steps, passes included).
pub const MAX_DEPTH: usize = 200;

/// The most orders of the player's triggered abilities put on the stack
/// together that are searched (rule 603.3b): past it, a gap.
const TRIGGER_ORDERS: usize = 5040;

/// The most states a worker keeps applied ahead along its line (the moves
/// of each state on it not searched yet, with the states they lead to, as
/// the move generator checked them): past it, a state's moves keep only
/// their actions and are applied again when searched.
const HELD_STATES: usize = 2000;

impl Default for Options {
    fn default() -> Self {
        Options {
            time_limit: Duration::from_secs(60),
            max_nodes: u64::MAX,
            first_win: false,
            max_signatures: 64,
            threads: 1,
            hunters: true,
            inline: false,
            table_bytes: 1 << 30,
            max_depth: MAX_DEPTH,
            without: vec![],
        }
    }
}

/// What the workers share.
struct Shared {
    start: GameState,
    ctx: Context,
    opts: Options,
    t0: Clock,
    table: Table,
    gaps: Mutex<Gaps>,
    opponent_asked: Mutex<BTreeMap<String, u64>>,
    nodes: AtomicU64,
    applies: AtomicU64,
    stop: AtomicBool,
    truncated: Mutex<Option<&'static str>>,
    /// Winning lines the hunting workers found: the steps from the start to
    /// a state known to win (won there, or settled as a win in the table).
    found: Mutex<Vec<(Vec<LineStep>, Key)>>,
    /// Some worker reached a won state.
    won: AtomicBool,
    /// The longest line any worker has been down (steps from the start).
    max_depth: AtomicU64,
    /// Lines cut because they went back to a state on the line.
    cycle_cuts: AtomicU64,
    /// Cards fetched during the search already checked (`check_fetched`).
    fetched: Mutex<HashSet<mtg_engine_core::OracleId>>,
}

impl Shared {
    /// The player's moves in `s`, but those `Options::without` leaves out.
    fn moves(&self, s: &GameState, gaps: &mut Gaps) -> Vec<Move> {
        let mut found = moves(s, &self.ctx, gaps);
        if !self.opts.without.is_empty() {
            found.retain(|m| {
                describe(s, &m.action)
                    .is_none_or(|w| !self.opts.without.iter().any(|x| w.contains(x.as_str())))
            });
        }
        found
    }

    /// A state's key in the table.
    fn key(&self, s: &GameState) -> Key {
        key_with(s, self.ctx.canon)
    }
    /// With the types of mana spent left out of the keys, a card the
    /// rules fetched during the search (outside the start's card table)
    /// must not read them: if one does, a gap.
    fn check_fetched(&self, s: &GameState) {
        if !self.ctx.canon.mana_spent_lengths || s.card_table.len() == self.start.card_table.len() {
            return;
        }
        let mut checked = self.fetched.lock().expect("fetched");
        for (id, card) in s.card_table.iter() {
            if self.start.card_table.contains(id) || !checked.insert(id.clone()) {
                continue;
            }
            if crate::moves::reads_mana_spent(card) {
                self.gaps
                    .lock()
                    .expect("gaps")
                    .add("a card fetched during the search reads the mana spent");
            }
        }
    }
    fn get(&self, k: Key) -> Option<(bool, bool)> {
        self.table.get(k)
    }
    fn put(&self, k: Key, e: Entry) {
        self.table.put(k, e);
    }
}

/// A search from a start position.
pub struct Search {
    shared: Shared,
}

/// A finished search: its report, and what it settled about each state.
pub struct Finished {
    pub report: Report,
    table: Frozen,
    canon: crate::canon::Canon,
}

impl Finished {
    /// Whether the state keyed `k` was found winning (`Some(true)`), found
    /// not winning with every line from it searched (`Some(false)`), or
    /// not settled (or evicted from the table).
    pub fn known(&self, k: Key) -> Option<bool> {
        self.table
            .get(k)
            .and_then(|e| (e.win || e.complete).then_some(e.win))
    }

    /// `known` of a state.
    pub fn known_state(&self, s: &GameState) -> Option<bool> {
        self.known(key_with(s, self.canon))
    }
}

/// The result of a search.
#[derive(Debug, serde::Serialize)]
pub struct Report {
    /// Whether the start has a winning line (a win found is always real:
    /// it was played by the replay rule).
    pub win: bool,
    /// Every line was searched and every choice enumerated: there is no
    /// winning line but those found, and with none found, no win at all.
    pub exhaustive: bool,
    pub gaps: Gaps,
    pub truncated: Option<&'static str>,
    pub opponent_asked: BTreeMap<String, u64>,
    pub nodes: u64,
    pub applies: u64,
    pub elapsed: Duration,
    /// Each distinct winning signature (see `describe`), with one line
    /// (its words) for it.
    pub signatures: Vec<(Vec<String>, Vec<String>)>,
    pub signatures_truncated: bool,
    /// How many winning lines there are (paths in the winning graph, passes
    /// and trigger orders included).
    pub winning_paths: u128,
    /// The card names that appear in some winning line's actions.
    pub cards_in_wins: BTreeSet<String>,
    /// States in the table at the end, and the bytes it took.
    pub table_entries: usize,
    pub table_bytes: usize,
    /// States evicted from the table to keep it in its budget (each only
    /// costs searching it again if met), and how many of those were wins
    /// (whose winning lines the report then lacks: `signatures_truncated`).
    pub evicted: u64,
    pub evicted_wins: u64,
    /// The longest line searched, in steps.
    pub max_depth: u64,
    /// The keys left out the types and sources of mana spent (no card in
    /// the game reads them: `canon::Canon::mana_spent_lengths`).
    pub mana_spent_lengths: bool,
    /// Lines cut because they went back to a state on the line.
    pub cycle_cuts: u64,
}

impl Search {
    pub fn new(start: GameState, opts: Options) -> Search {
        let ctx = Context::of(&start);
        let root = key_with(&start, ctx.canon);
        Search {
            shared: Shared {
                ctx,
                start,
                table: Table::new(opts.table_bytes, root),
                opts,
                t0: Clock::start(Duration::MAX),
                gaps: Mutex::new(Gaps::default()),
                opponent_asked: Mutex::new(BTreeMap::new()),
                nodes: AtomicU64::new(0),
                applies: AtomicU64::new(0),
                stop: AtomicBool::new(false),
                truncated: Mutex::new(None),
                found: Mutex::new(vec![]),
                won: AtomicBool::new(false),
                max_depth: AtomicU64::new(0),
                fetched: Mutex::new(HashSet::new()),
                cycle_cuts: AtomicU64::new(0),
            },
        }
    }

    pub fn run(self) -> Report {
        self.run_keep().report
    }

    /// What the move generator couldn't enumerate so far.
    pub fn gaps_so_far(&self) -> Gaps {
        self.shared.gaps.lock().expect("gaps").clone()
    }

    /// Every state the player can reach from `s` in one move (with the
    /// trigger orders and replacement orders that go with it), and the
    /// steps that get there: what the search expands `s` into.
    pub fn successors(&mut self, s: &GameState) -> Vec<(Vec<LineStep>, GameState)> {
        let mut w = Worker::new(&self.shared, 0);
        let mut gaps = Gaps::default();
        let candidates = self.shared.moves(s, &mut gaps);
        self.shared.gaps.lock().expect("gaps").merge(&gaps);
        let mut complete = true;
        let mut out = vec![];
        for m in candidates {
            for c in w.children(s, m, &mut complete) {
                if let Some(state) = c.state() {
                    out.push((c.steps, state));
                }
            }
        }
        out
    }

    /// `run`, keeping what the search settled about each state.
    pub fn run_keep(mut self) -> Finished {
        self.shared.t0 = Clock::start(self.shared.opts.time_limit);
        let shared = &self.shared;
        let start = shared.start.clone();
        let root = shared.key(&start);
        let threads = shared.opts.threads.max(1);
        let work = move |id: usize, start: GameState| {
            let mut w = Worker::new(shared, id);
            if w.hunter {
                if w.deepens {
                    w.deepen(&start, root);
                } else {
                    w.hunt(&start, root);
                }
                // A win is known: what's left is to search every line,
                // which the hunter joins.
                if !shared.stop.load(Ordering::Relaxed) {
                    w.hunter = false;
                    w.visit(start, root);
                    shared.stop.store(true, Ordering::Relaxed);
                }
            } else {
                w.visit(start, root);
                // The start is settled: the others can stop.
                shared.stop.store(true, Ordering::Relaxed);
            }
        };
        if shared.opts.inline {
            // One worker, on this thread (no threads in wasm).
            work(0, start);
        } else {
            std::thread::scope(|scope| {
                for id in 0..threads {
                    let start = start.clone();
                    std::thread::Builder::new()
                        .stack_size(512 << 20)
                        .spawn_scoped(scope, move || work(id, start))
                        .expect("worker thread");
                }
            });
        }
        let (evicted, evicted_wins) = self.shared.table.evictions();
        let table = self.shared.table.freeze();
        let entry = table.get(root).cloned().unwrap_or_default();
        let opts = &self.shared.opts;
        // The signatures' memo gets a quarter of the table's budget.
        let mut sigs = Sigs::new(opts.max_signatures, opts.table_bytes / 4);
        let (mut sigs_found, mut sig_trunc) = if entry.win {
            sigs.of(&table, root)
        } else {
            (vec![], false)
        };
        // The hunters' lines: each prefix, then every winning line from
        // the state it reached.
        let found = self.shared.found.into_inner().expect("found");
        let mut found_cards: BTreeSet<String> = BTreeSet::new();
        for (prefix, k) in &found {
            let Some((words, cards)) = prefix_words(&self.shared.start, prefix) else {
                continue;
            };
            found_cards.extend(cards);
            let (rest, t) = sigs.of(&table, *k);
            sig_trunc |= t;
            for (sig, line) in rest {
                let mut s2 = sig.clone();
                s2.extend(words.iter().cloned());
                s2.sort();
                if sigs_found.iter().any(|(x, _)| *x == s2) {
                    continue;
                }
                if sigs_found.len() >= opts.max_signatures {
                    sig_trunc = true;
                    break;
                }
                let mut l2 = words.clone();
                l2.extend(line);
                sigs_found.push((s2, l2));
            }
        }
        drop(sigs);
        sigs_found.sort();
        let win = entry.win || !found.is_empty();
        let mut paths_memo = HashMap::new();
        let winning_paths = if entry.win {
            paths(&table, root, &mut paths_memo)
        } else {
            0
        };
        drop(paths_memo);
        let mut cards = found_cards;
        for (_, e) in table.entries().filter(|(_, e)| e.win) {
            for edge in &e.edges {
                cards.extend(edge.cards.iter().cloned());
            }
        }
        let gaps = self.shared.gaps.into_inner().expect("gaps");
        let opponent_asked = self.shared.opponent_asked.into_inner().expect("asked");
        let truncated = self.shared.truncated.into_inner().expect("truncated");
        let first_win_stopped = opts.first_win && win;
        let exhaustive = entry.complete
            && gaps.is_empty()
            && opponent_asked.is_empty()
            && truncated.is_none()
            && !first_win_stopped;
        let report = Report {
            win,
            exhaustive,
            gaps,
            truncated,
            opponent_asked,
            nodes: self.shared.nodes.load(Ordering::Relaxed),
            applies: self.shared.applies.load(Ordering::Relaxed),
            elapsed: self.shared.t0.elapsed(),
            signatures: sigs_found,
            signatures_truncated: sig_trunc || first_win_stopped || evicted_wins > 0,
            winning_paths,
            cards_in_wins: cards,
            table_entries: table.len(),
            table_bytes: table.bytes(),
            evicted,
            evicted_wins,
            max_depth: self.shared.max_depth.load(Ordering::Relaxed),
            mana_spent_lengths: self.shared.ctx.canon.mana_spent_lengths,
            cycle_cuts: self.shared.cycle_cuts.load(Ordering::Relaxed),
        };
        Finished {
            report,
            table,
            canon: self.shared.ctx.canon,
        }
    }
}

struct Worker<'a> {
    shared: &'a Shared,
    id: usize,
    on_path: HashSet<Key>,
    rng: u64,
    /// A hunting worker (`hunt`): it plays random lines from the start
    /// instead of searching exhaustively.
    hunter: bool,
    /// A hunter's line so far: the steps from the start.
    path: Vec<Vec<LineStep>>,
    /// A hunter's memo of the states it expanded (most are near the start,
    /// where every line passes), each one's children.
    expanded: HashMap<Key, Rc<Vec<Expanded>>>,
    /// States this worker has expanded (`Entry::work`).
    expansions: u64,
    /// Children the hunter's memo (`expanded`) holds.
    expanded_children: usize,
    /// Applied states the moves along the worker's line hold
    /// (`HELD_STATES`).
    held: usize,
    /// A hunter that searches by deepening (`deepen`) instead of playing
    /// random lines.
    deepens: bool,
    /// How readily a random hunter's current line passes with the stack
    /// empty (`pick_any`): passing weighs as one other move (0), a quarter
    /// of them (1) or half of them (2).
    pass_bias: u32,
    /// A deepening hunter's memo: the largest budget each state was
    /// searched with and didn't win (`deepen`).
    failed: HashMap<Key, u32>,
}

/// A child of a state, built when it's searched: the steps to it, the
/// state the move led to (shared by every order of the triggered abilities
/// it put on the stack: up to 5040 of them), and the orders to put them in.
#[derive(Clone)]
pub struct Child {
    pub steps: Vec<LineStep>,
    base: Rc<GameState>,
    orders: Vec<OrderTriggers>,
}

impl Child {
    /// The child state (`None` if an order can't be put in).
    pub fn state(&self) -> Option<GameState> {
        let mut st = (*self.base).clone();
        for o in &self.orders {
            st = order_triggers_in(&st, o).ok()?;
        }
        Some(st)
    }
}

/// A child in a hunter's memo: its key and its [`threat`].
struct Expanded {
    child: Child,
    key: Key,
    threat: i32,
}

/// The most actions a deepening hunter's lines take by choice (the longest
/// stored solution takes 15).
const DEEPEN_MAX: u32 = 24;

/// At most this many states a deepening hunter remembers having failed.
const DEEPEN_MEMO: usize = 1 << 20;

/// What a move costs a deepening hunter (`Worker::deepen`): an action the
/// player takes by choice (casting, activating, playing a land, a special
/// action, attacking with something) is 1; passing and answering a
/// decision (targets, choices, costs, blocks' damage, no attack) are free.
fn budget_cost(s: &GameState, a: &GameAction) -> u32 {
    match a {
        GameAction::PassPriority { .. } => 0,
        GameAction::DeclareAttackers { attackers, .. } => u32::from(!attackers.is_empty()),
        _ if s.pending.is_some() => 0,
        _ => 1,
    }
}

/// At most this many children of expanded states a hunter remembers.
const HUNT_MEMO: usize = 2000;

impl<'a> Worker<'a> {
    fn new(shared: &'a Shared, id: usize) -> Self {
        Worker {
            shared,
            id,
            on_path: HashSet::new(),
            rng: 0x9E37_79B9_7F4A_7C15 ^ (id as u64).wrapping_mul(0xD1B5_4A32_D192_ED03),
            // Of several workers, every third from the second on hunts:
            // the first, third, ... of them by deepening, the others by
            // random lines.
            hunter: shared.opts.hunters && id % 3 == 1,
            deepens: (id / 3).is_multiple_of(2),
            failed: HashMap::new(),
            pass_bias: 0,
            path: vec![],
            expanded: HashMap::new(),
            expansions: 0,
            expanded_children: 0,
            held: 0,
        }
    }

    /// A hunter's search: random lines from the start, one after another,
    /// until the search ends or some hunter has found a win (the hunter
    /// then searches exhaustively like the others). At each state it picks
    /// one move at random: with the stack empty, passing (moving on) as
    /// likely as any one other move, or as a quarter or half of them (each
    /// line drawing one of the three: lines of every length); with spells
    /// or abilities on it, letting the top resolve as likely as all the
    /// others together. A line that wins is recorded
    /// (`found`); one that reaches a state the table has settled stops
    /// there. A hunter never writes the table but for the leaves it
    /// reaches (won or lost: settled by the rules), since it searches no
    /// state fully.
    fn hunt(&mut self, start: &GameState, root: Key) {
        while !self.stopped() {
            if self.shared.won.load(Ordering::Relaxed) {
                return;
            }
            let mut s = start.clone();
            let mut k = root;
            self.path.clear();
            // How readily this line passes with the stack empty (`pick_any`):
            // lines of every length, solutions of a few actions among them.
            self.pass_bias = (self.next_rand() % 3) as u32;
            for _ in 0..1000 {
                if self.stopped() {
                    return;
                }
                match outcome(&self.shared.start, &s) {
                    Outcome::Won => {
                        self.shared.put(
                            k,
                            Entry {
                                win: true,
                                complete: true,
                                won_here: true,
                                ..Entry::default()
                            },
                        );
                        self.found(k);
                        self.shared.won.store(true, Ordering::Relaxed);
                        break;
                    }
                    Outcome::Lost => break,
                    Outcome::Playing => {}
                }
                if let Some((win, complete)) = self.shared.get(k) {
                    if win {
                        self.found(k);
                    }
                    if win || complete {
                        break;
                    }
                }
                let children = self.expand(&s, k);
                if children.is_empty() {
                    break;
                }
                let i = self.pick(&s, &children);
                let e = &children[i];
                let Some(next) = e.child.state() else { break };
                self.path.push(e.child.steps.clone());
                s = next;
                k = e.key;
            }
        }
    }

    /// A deepening hunter's search: every line with at most 1, then 2, 3,
    /// ... actions taken by choice (`budget_cost`: casting, activating,
    /// playing a land, attacking with something; passing and answering a
    /// decision are free), depth first, until the search ends or some
    /// hunter has found a win. A solution of a few actions is found in
    /// the time it takes to try every line of that many actions, however
    /// large the rest of the tree is. Like `hunt`, it writes the table only
    /// for the won leaves it reaches, and records each winning line.
    /// (A state that failed only because a line went back to a state on
    /// it may be remembered as failed: a hunter needn't find every win.)
    fn deepen(&mut self, start: &GameState, root: Key) {
        for budget in 1..=DEEPEN_MAX {
            if self.stopped() || self.shared.won.load(Ordering::Relaxed) {
                return;
            }
            // `failed` is kept: a state that failed with a budget fails
            // with any smaller one, in this round as in the last.
            self.path.clear();
            self.on_path.clear();
            let found = self.deepen_from(start.clone(), root, budget);
            if std::env::var("SOLVER_DEBUG").is_ok() {
                eprintln!(
                    "debug: worker {} budget {budget} done at {:.1}s, {} failed states",
                    self.id,
                    self.shared.t0.elapsed().as_secs_f64(),
                    self.failed.len()
                );
            }
            if found {
                return;
            }
        }
    }

    /// `deepen` below `s` (keyed `k`) with `budget` actions left: whether
    /// it found a win.
    fn deepen_from(&mut self, s: GameState, k: Key, budget: u32) -> bool {
        if self.stopped() || self.shared.won.load(Ordering::Relaxed) {
            return false;
        }
        match outcome(&self.shared.start, &s) {
            Outcome::Won => {
                self.shared.put(
                    k,
                    Entry {
                        win: true,
                        complete: true,
                        won_here: true,
                        ..Entry::default()
                    },
                );
                self.found(k);
                self.shared.won.store(true, Ordering::Relaxed);
                return true;
            }
            Outcome::Lost => return false,
            Outcome::Playing => {}
        }
        if let Some((win, complete)) = self.shared.get(k) {
            if win {
                self.found(k);
                return true;
            }
            if complete {
                return false;
            }
        }
        if self.failed.get(&k).is_some_and(|b| *b >= budget)
            || self.on_path.contains(&k)
            || self.on_path.len() >= self.shared.opts.max_depth
        {
            return false;
        }
        self.shared.nodes.fetch_add(1, Ordering::Relaxed);
        // No action left to take by choice, and nothing to decide: the only
        // move is to pass (the rest needn't be generated).
        let candidates = if budget == 0 && s.pending.is_none() {
            if s.priority != Some(YOU) {
                return false;
            }
            vec![Move {
                action: GameAction::pass(YOU),
                applied: None,
            }]
        } else {
            let mut gaps = Gaps::default();
            let mut c = self.shared.moves(&s, &mut gaps);
            // Each deepening hunter in its own order.
            for i in (1..c.len()).rev() {
                let j = (self.next_rand() % (i as u64 + 1)) as usize;
                c.swap(i, j);
            }
            order_moves(&s, &mut c);
            c
        };
        self.on_path.insert(k);
        let mut seen: BTreeSet<Key> = BTreeSet::new();
        let mut won = false;
        // The children within the budget, the most damage dealt and
        // threatened first (`threat`; ties in the moves' order).
        let mut children: Vec<(Child, Key, i32, u32)> = vec![];
        for m in candidates {
            let cost = budget_cost(&s, &m.action);
            if cost > budget {
                continue;
            }
            let mut complete = true;
            for c in self.children(&s, m, &mut complete) {
                let Some(child) = c.state() else { continue };
                let ck = self.shared.key(&child);
                if seen.insert(ck) {
                    let t = threat(&self.shared.start, &child);
                    children.push((c, ck, t, cost));
                }
            }
        }
        children.sort_by_key(|c| std::cmp::Reverse(c.2));
        for (c, ck, _, cost) in children {
            let Some(child) = c.state() else { continue };
            self.path.push(c.steps);
            let w = self.deepen_from(child, ck, budget - cost);
            self.path.pop();
            if w {
                won = true;
                break;
            }
            if self.stopped() {
                break;
            }
        }
        self.on_path.remove(&k);
        if !won && !self.stopped() {
            if self.failed.len() >= DEEPEN_MEMO {
                self.failed.clear();
            }
            let b = self.failed.entry(k).or_insert(0);
            *b = (*b).max(budget);
        }
        won
    }

    /// The children of `s` (keyed `k`), remembered.
    fn expand(&mut self, s: &GameState, k: Key) -> Rc<Vec<Expanded>> {
        if let Some(c) = self.expanded.get(&k) {
            return c.clone();
        }
        self.shared.nodes.fetch_add(1, Ordering::Relaxed);
        let mut gaps = Gaps::default();
        let candidates = self.shared.moves(s, &mut gaps);
        let mut complete = true;
        let mut seen: BTreeSet<Key> = BTreeSet::new();
        let mut out = vec![];
        for m in candidates {
            for child in self.children(s, m, &mut complete) {
                let Some(state) = child.state() else { continue };
                let ck = self.shared.key(&state);
                if seen.insert(ck) {
                    let threat = threat(&self.shared.start, &state);
                    out.push(Expanded {
                        child,
                        key: ck,
                        threat,
                    });
                }
            }
        }
        let out = Rc::new(out);
        if self.expanded_children + out.len() > HUNT_MEMO {
            self.expanded.clear();
            self.expanded_children = 0;
        }
        self.expanded_children += out.len();
        self.expanded.insert(k, out.clone());
        out
    }

    /// A random child: half the time one of those with the most damage
    /// dealt and to deal ([`threat`]), else any, passing weighted as
    /// `hunt` says.
    fn pick(&mut self, s: &GameState, children: &[Expanded]) -> usize {
        if self.next_rand().is_multiple_of(2) {
            let best = children.iter().map(|c| c.threat).max().unwrap_or(0);
            let top: Vec<usize> = (0..children.len())
                .filter(|&i| children[i].threat == best)
                .collect();
            return top[(self.next_rand() % top.len() as u64) as usize];
        }
        self.pick_any(s, children)
    }

    /// A random child, passing weighted as `hunt` says.
    fn pick_any(&mut self, s: &GameState, children: &[Expanded]) -> usize {
        let is_pass = |c: &Expanded| {
            matches!(
                c.child.steps.first(),
                Some(LineStep::Action(GameAction::PassPriority { .. }))
            )
        };
        let n = children.len() as u64;
        let others = children.iter().filter(|c| !is_pass(c)).count() as u64;
        let pass_weight = if s.stack.is_empty() {
            match self.pass_bias {
                0 => 1,
                1 => (others / 4).max(1),
                _ => (others / 2).max(1),
            }
        } else {
            others.max(1)
        };
        let weight = |c: &Expanded| if is_pass(c) { pass_weight } else { 1 };
        let total: u64 = children.iter().map(weight).sum();
        let mut r = self.next_rand() % total.max(1);
        for (i, c) in children.iter().enumerate() {
            let w = weight(c);
            if r < w {
                return i;
            }
            r -= w;
        }
        (n - 1) as usize
    }

    /// A hunter reached a state known to win: the line there is a win.
    fn found(&self, k: Key) {
        if self.hunter {
            let line: Vec<LineStep> = self.path.iter().flatten().cloned().collect();
            let mut found = self.shared.found.lock().expect("found");
            // A few hundred lines are plenty to report from.
            if found.len() < 256 && !found.iter().any(|(l, _)| *l == line) {
                found.push((line, k));
            }
            drop(found);
            if self.shared.opts.first_win {
                self.shared.stop.store(true, Ordering::Relaxed);
            }
        }
    }

    fn next_rand(&mut self) -> u64 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        self.rng
    }

    fn stopped(&self) -> bool {
        let sh = self.shared;
        if sh.stop.load(Ordering::Relaxed) {
            return true;
        }
        let over_nodes = sh.nodes.load(Ordering::Relaxed) >= sh.opts.max_nodes;
        if over_nodes || sh.t0.elapsed() > sh.opts.time_limit {
            sh.truncated
                .lock()
                .expect("truncated")
                .get_or_insert(if over_nodes {
                    "node budget"
                } else {
                    "time limit"
                });
            sh.stop.store(true, Ordering::Relaxed);
            return true;
        }
        false
    }

    /// Searches from `s` (keyed `k`); returns (win, complete).
    fn visit(&mut self, s: GameState, k: Key) -> (bool, bool) {
        // Every state is searched once: a state found again (by another
        // order of the same actions, or by another worker) has the same
        // lines ahead.
        if let Some(r) = self.shared.get(k) {
            if r.0 {
                self.found(k);
            }
            return r;
        }
        if self.on_path.contains(&k) {
            // A cycle: a line through it is never needed (the line without
            // the loop does the same), but the result here depends on the
            // path, so nothing above is final.
            self.shared.cycle_cuts.fetch_add(1, Ordering::Relaxed);
            return (false, false);
        }
        match outcome(&self.shared.start, &s) {
            Outcome::Won => {
                self.shared.put(
                    k,
                    Entry {
                        win: true,
                        complete: true,
                        won_here: true,
                        ..Entry::default()
                    },
                );
                if self.shared.opts.first_win {
                    self.shared.stop.store(true, Ordering::Relaxed);
                }
                self.found(k);
                self.shared.won.store(true, Ordering::Relaxed);
                return (true, true);
            }
            // Not kept in the table: judging it again costs nothing.
            Outcome::Lost => return (false, true),
            Outcome::Playing => {}
        }
        if self.stopped() {
            return (false, false);
        }
        if self.on_path.len() >= self.shared.opts.max_depth {
            self.shared.gaps.lock().expect("gaps").add(format!(
                "a line longer than {} steps",
                self.shared.opts.max_depth
            ));
            return (false, false);
        }
        self.shared.nodes.fetch_add(1, Ordering::Relaxed);
        self.expansions += 1;
        let expansions_before = self.expansions;
        self.on_path.insert(k);
        self.shared
            .max_depth
            .fetch_max(self.on_path.len() as u64, Ordering::Relaxed);
        let mut entry = Entry {
            complete: true,
            ..Entry::default()
        };
        let mut gaps = Gaps::default();
        let mut candidates = self.shared.moves(&s, &mut gaps);
        if !gaps.is_empty() {
            self.shared.gaps.lock().expect("gaps").merge(&gaps);
            entry.complete = false;
        }
        // Workers after the first spread out: each its own order.
        if self.id > 0 {
            for i in (1..candidates.len()).rev() {
                let j = (self.next_rand() % (i as u64 + 1)) as usize;
                candidates.swap(i, j);
            }
        }
        order_moves(&s, &mut candidates);
        // The applied states the moves hold, within the worker's bound.
        let mut held = candidates.iter().filter(|m| m.applied.is_some()).count();
        if self.held + held > HELD_STATES {
            for m in &mut candidates {
                m.applied = None;
            }
            held = 0;
        }
        self.held += held;
        let mut seen: BTreeSet<Key> = BTreeSet::new();
        let mut stopped = false;
        'moves: for m in candidates {
            if m.applied.is_some() && held > 0 {
                held -= 1;
                self.held -= 1;
            }
            for c in self.children(&s, m, &mut entry.complete) {
                let Some(child) = c.state() else { continue };
                let steps = c.steps;
                let ck = {
                    let _t = crate::prof::time(8);
                    self.shared.key(&child)
                };
                self.shared.check_fetched(&child);
                if !seen.insert(ck) {
                    continue;
                }
                let (win, complete) = self.visit(child, ck);
                if !complete {
                    entry.complete = false;
                }
                if win {
                    entry.win = true;
                    let cards: Vec<String> = steps
                        .iter()
                        .filter_map(|st| match st {
                            LineStep::Action(a) => Some(cards_named(&s, a)),
                            _ => None,
                        })
                        .flatten()
                        .collect();
                    entry.edges.push(Edge {
                        words: signature_words(&s, &steps),
                        cards,
                        child: ck,
                    });
                }
                if self.shared.stop.load(Ordering::Relaxed) {
                    stopped = true;
                    break 'moves;
                }
            }
        }
        self.on_path.remove(&k);
        // Moves left unsearched (stopped): their states are dropped.
        self.held -= held;
        if stopped && !entry.win {
            // Cut short: nothing is known here.
            return (false, false);
        }
        if stopped {
            entry.complete = false;
        }
        entry.work = u32::try_from(self.expansions - expansions_before + 1).unwrap_or(u32::MAX);
        let result = (entry.win, entry.complete);
        self.shared.put(k, entry);
        result
    }

    /// The states a move leads to: the move applied (with the opponent's
    /// answers and the deadline), and every order of the player's triggered
    /// abilities that went on the stack together, and every order of
    /// replacement effects where the engine says it matters.
    fn children(&mut self, s: &GameState, m: Move, complete: &mut bool) -> Vec<Child> {
        let mut variants: Vec<(GameAction, Result<GameState, String>)> = vec![];
        let first = match m.applied {
            Some(a) => Ok(a),
            None => {
                self.shared.applies.fetch_add(1, Ordering::Relaxed);
                let _t = crate::prof::time(6);
                apply(s, m.action.clone(), &flags()).map_err(|e| e.to_string())
            }
        };
        // Rule 616.1e: other orders of replacement effects.
        if let Ok(after) = &first
            && !after.replacement_choices.is_empty()
        {
            let choices = after.replacement_choices.clone();
            let per: Vec<Vec<Vec<usize>>> = choices
                .iter()
                .map(|c| permutations(&(0..c.effects.len()).collect::<Vec<_>>()))
                .collect();
            for combo in product(&per) {
                let order: Vec<ReplacementOrder> = choices
                    .iter()
                    .zip(&combo)
                    .filter(|(c, o)| **o != c.order)
                    .map(|(c, o)| ReplacementOrder {
                        choice: c.index,
                        order: o.clone(),
                    })
                    .collect();
                if order.is_empty() {
                    continue;
                }
                let a = m.action.clone().replacement_order(order);
                self.shared.applies.fetch_add(1, Ordering::Relaxed);
                let r = apply(s, a.clone(), &flags()).map_err(|e| e.to_string());
                if let Ok(r2) = &r
                    && r2.replacement_choices.len() != choices.len()
                {
                    self.shared
                        .gaps
                        .lock()
                        .expect("gaps")
                        .add("replacement choices that change with the order chosen");
                    *complete = false;
                }
                variants.push((a, r));
            }
        }
        variants.insert(0, (m.action, first));
        let mut out = vec![];
        for (action, result) in variants {
            let Ok(after) = result else { continue };
            // Lost at the deadline: a leaf, never a win. What the opponent is
            // asked in their own turn is no part of the puzzle.
            if past_deadline(s, &after) {
                continue;
            }
            let settled = {
                let _t = crate::prof::time(7);
                settle(after)
            };
            let after = match settled {
                Ok(a) => a,
                Err(Refused::OpponentAsked(kind)) => {
                    *self
                        .shared
                        .opponent_asked
                        .lock()
                        .expect("asked")
                        .entry(kind)
                        .or_insert(0) += 1;
                    *complete = false;
                    continue;
                }
                Err(_) => continue,
            };
            let after = match hold_at_deadline(s, after) {
                After::State(a) => *a,
                // Lost at the deadline: a leaf, never a win.
                After::Held => continue,
            };
            // Rule 603.3b: the player's triggers that went on the stack
            // together, in every order.
            let groups = trigger_groups(&after, YOU);
            let after = Rc::new(after);
            if groups.is_empty() {
                out.push(Child {
                    steps: vec![LineStep::Action(action)],
                    base: after,
                    orders: vec![],
                });
                continue;
            }
            let orders: Vec<usize> = groups.iter().map(|g| factorial(g.len())).collect();
            if orders.iter().fold(1usize, |a, b| a.saturating_mul(*b)) > TRIGGER_ORDERS {
                self.shared
                    .gaps
                    .lock()
                    .expect("gaps")
                    .add("over 5040 orders of triggered abilities (first ones)");
                *complete = false;
            }
            // Each group's orders (the first 5040 of a larger one), and
            // the first 5040 combinations, made without the rest.
            let defaults: Vec<Vec<mtg_engine_core::ObjectId>> =
                groups.iter().map(|g| resolve_order(&after, g)).collect();
            let per: Vec<Vec<Vec<mtg_engine_core::ObjectId>>> = defaults
                .iter()
                .map(|d| permutations_capped(d, TRIGGER_ORDERS))
                .collect();
            for combo in product_iter(&per).take(TRIGGER_ORDERS) {
                let mut steps = vec![LineStep::Action(action.clone())];
                let mut reorders = vec![];
                for (default, order) in defaults.iter().zip(&combo) {
                    if order == default {
                        continue;
                    }
                    let o = OrderTriggers {
                        player: YOU,
                        order: order.clone(),
                    };
                    steps.push(LineStep::Order {
                        order_triggers: o.clone(),
                    });
                    reorders.push(o);
                }
                out.push(Child {
                    steps,
                    base: after.clone(),
                    orders: reorders,
                });
            }
        }
        out
    }
}

/// How much damage the opponent has taken since `start`, and how much
/// the player's creatures threaten this turn: before attackers are
/// declared, the power of each creature that can still attack (untapped,
/// not summoning sick or with haste), twice for double strike; in combat,
/// of each attacker. Only a hunter's guide (`Worker::pick`), not a bound.
fn threat(start: &GameState, s: &GameState) -> i32 {
    use mtg_engine_core::Keyword;
    use mtg_engine_core::turn::Step;
    let dealt = start.player(crate::play::OPP).life - s.player(crate::play::OPP).life;
    let before_attacks = crate::play::step_index(s.turn.step)
        < crate::play::step_index(Step::DeclareAttackers)
        || (s.turn.step == Step::DeclareAttackers && s.pending.is_some());
    let in_combat = !before_attacks
        && crate::play::step_index(s.turn.step) <= crate::play::step_index(Step::CombatDamage);
    if !before_attacks && !in_combat {
        return dealt * 2;
    }
    let threat: i32 = s.with_layers(|| {
        s.battlefield
            .iter()
            .filter_map(|id| s.object(*id))
            .filter(|o| o.controller == YOU)
            .filter(|o| {
                if in_combat {
                    o.attacking.is_some()
                } else {
                    !o.tapped && (!o.summoning_sick || s.has_keyword(o.id, Keyword::Haste))
                }
            })
            .filter(|o| s.characteristics_arc(o.id).is_some_and(|c| c.is_creature()))
            .map(|o| {
                let power = s.power(o.id).unwrap_or(0).max(0);
                if s.has_keyword(o.id, Keyword::DoubleStrike) {
                    2 * power
                } else {
                    power
                }
            })
            .sum()
    });
    dealt * 2 + threat
}

/// The order moves are searched in, to find wins sooner (the order never
/// changes what an exhaustive search finds): with spells or abilities on
/// the stack, passing (letting the top resolve) first; with the stack
/// empty, passing (moving on to the next step) last, so a line does what it
/// can in a step before leaving it; declarations of attackers with the
/// most attackers first. The rest keep their order.
fn order_moves(s: &GameState, moves: &mut [Move]) {
    if s.pending.is_some() {
        moves.sort_by_key(|m| match &m.action {
            GameAction::DeclareAttackers { attackers, .. } => std::cmp::Reverse(attackers.len()),
            _ => std::cmp::Reverse(0),
        });
        return;
    }
    let is_pass = |m: &Move| matches!(m.action, GameAction::PassPriority { .. });
    let first = !s.stack.is_empty();
    moves.sort_by_key(|m| is_pass(m) != first);
}

type SigList = (Vec<(Vec<String>, Vec<String>)>, bool);

/// The winning signatures below each state, memoized within a memory
/// budget: past it, states not memoized yet count as truncated.
struct Sigs {
    max: usize,
    memo: HashMap<Key, SigList>,
    /// Bytes the memo may still take.
    budget: usize,
}

impl Sigs {
    fn new(max: usize, budget: usize) -> Sigs {
        Sigs {
            max,
            memo: HashMap::new(),
            budget,
        }
    }

    /// The distinct winning signatures from `k`, with a line for each.
    fn of(&mut self, table: &Frozen, k: Key) -> SigList {
        if let Some(r) = self.memo.get(&k) {
            return r.clone();
        }
        if self.budget == 0 {
            return (vec![], true);
        }
        // Guard against cycles in the winning graph.
        self.memo.insert(k, (vec![], true));
        let Some(e) = table.get(k) else {
            return (vec![], true);
        };
        if e.won_here {
            let r = (vec![(vec![], vec![])], false);
            self.memo.insert(k, r.clone());
            return r;
        }
        let mut out: BTreeMap<Vec<String>, Vec<String>> = BTreeMap::new();
        let mut truncated = false;
        'edges: for edge in &e.edges {
            let (child, t) = self.of(table, edge.child);
            truncated |= t;
            for (sig, line) in child {
                let mut s2 = sig.clone();
                s2.extend(edge.words.iter().cloned());
                s2.sort();
                let mut l2 = edge.words.clone();
                l2.extend(line);
                out.entry(s2).or_insert(l2);
                if out.len() >= self.max {
                    truncated = true;
                    break 'edges;
                }
            }
        }
        let r = (out.into_iter().collect::<Vec<_>>(), truncated);
        let bytes = 64
            + r.0
                .iter()
                .flat_map(|(a, b)| a.iter().chain(b))
                .map(|w| w.len() + 24)
                .sum::<usize>();
        self.budget = self.budget.saturating_sub(bytes);
        self.memo.insert(k, r.clone());
        r
    }
}

fn paths(table: &Frozen, k: Key, memo: &mut HashMap<Key, u128>) -> u128 {
    if let Some(n) = memo.get(&k) {
        return *n;
    }
    memo.insert(k, 0);
    let Some(e) = table.get(k) else { return 0 };
    let n = if e.won_here {
        1
    } else {
        e.edges
            .iter()
            .map(|edge| paths(table, edge.child, memo))
            .fold(0u128, |a, b| a.saturating_add(b))
    };
    memo.insert(k, n);
    n
}

/// A line's steps in words (passes and mana abilities left out) and the
/// cards its actions name, played from `start`; `None` if it doesn't play.
fn prefix_words(start: &GameState, steps: &[LineStep]) -> Option<(Vec<String>, Vec<String>)> {
    let mut s = start.clone();
    let mut words = vec![];
    let mut cards = vec![];
    for step in steps {
        words.extend(signature_words(&s, std::slice::from_ref(step)));
        if let LineStep::Action(a) = step {
            cards.extend(cards_named(&s, a));
        }
        match crate::play::play_step(&s, step) {
            Ok(After::State(next)) => s = *next,
            _ => return None,
        }
    }
    Some((words, cards))
}

/// A stored line's signature: its steps in words, sorted (passes and mana
/// abilities left out).
pub fn line_signature(start: &GameState, steps: &[LineStep]) -> Option<Vec<String>> {
    let mut s = start.clone();
    let mut words = vec![];
    for step in steps {
        words.extend(signature_words(&s, std::slice::from_ref(step)));
        match crate::play::play_step(&s, step) {
            Ok(After::State(next)) => s = *next,
            _ => return None,
        }
    }
    words.sort();
    Some(words)
}
