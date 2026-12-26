//! The search: depth first over every line from the start, by the replay
//! rule, with a transposition table keyed by position (`position`), run by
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
use mtg_engine_core::lookups::{Lookups, STEPS_TOLD, Steps, Watch, step_told};
use mtg_engine_core::turn::Step;
use mtg_engine_core::{GameAction, GameState};

use crate::play::apply;

use crate::canon::Key;
use crate::describe::{cards_named, describe, signature_words};
use crate::gaps::{Gaps, factorial, permutations, permutations_capped, product, product_iter};
use crate::moves::{Context, Move, moves};
use crate::play::{
    After, LineStep, OrderTriggers, Outcome, Refused, YOU, flags, hold_at_deadline,
    order_triggers_in, outcome, past_deadline, resolve_order, settle, trigger_groups,
};
use crate::position::{LeftOut, Position};
use crate::table::{Edge, Entry, Frozen, Table, Unlike};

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
    /// `Worker::hunt`, alternately) before it searches exhaustively, until
    /// one is found or for a while (`HUNT_FOR`).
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
    /// position never repeats one, so the cycle check can't cut it: without a bound its line, and the memory the search
    /// holds along it, would grow for ever.
    pub max_depth: usize,
    /// Moves left out of the search: those whose words (`describe`) contain
    /// one of these. A search that ends without a win is then a proof that
    /// every win makes such a move.
    pub without: Vec<String>,
    /// Of the times a state is met again through one that isn't the same
    /// state (`canon::key`), check one in this many (0: none): play every
    /// move of both and compare the positions they lead to (`Merges`).
    pub check_merges: u64,
    /// Search every step in full, also those where whatever can be done
    /// could have been done the phase before (`Worker::visit`).
    pub all_steps: bool,
}

/// What `Options::check_merges` found.
#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct Merges {
    /// States met again through one that differs.
    pub met: u64,
    pub checked: u64,
    /// Those whose moves lead elsewhere.
    pub wrong: u64,
    /// The first few of those pairs.
    #[serde(skip)]
    pub pairs: Vec<(GameState, GameState)>,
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

/// How many times on a line an ability that costs nothing is activated.
/// Where that goes back to a position on the line it's cut there; one that
/// makes a new one each time (one more effect) could go on for ever, so past
/// this many such activations (`Move::free`) are left out, as a gap.
const FREE_REPEATS: usize = 3;

/// The most states a worker keeps applied ahead along its line (the moves
/// of each state on it not searched yet, with the states they lead to, as
/// the move generator checked them): past it, a state's moves keep only
/// their actions and are applied again when searched.
const HELD_STATES: usize = 2000;

/// The longest hunters hunt while no win is found: a quarter of the time
/// limit, and no more than this. Then they search exhaustively too.
const HUNT_FOR: Duration = Duration::from_secs(60);

/// The most moves kept for when the search starts over (`Shared::played`).
const PLAYED_MOVES: usize = 200_000;

/// The most states `Options::check_merges` keeps to compare others with.
const CHECKED_STATES: usize = 60_000;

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
            check_merges: 0,
            all_steps: false,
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
    /// Steps passed over, or searched only by passing (`Worker::visit`).
    skipped: AtomicU64,
    /// Cards fetched during the search already checked (`check_fetched`).
    fetched: Mutex<HashSet<mtg_engine_core::OracleId>>,
    /// What the keys keep.
    position: Position,
    /// What the workers looked up that the keys leave out: the search
    /// starts over with keys that keep it (`Search::run_keep`).
    left_out: Mutex<Lookups>,
    widen: AtomicBool,
    steps: Mutex<StepNotes>,
    /// The moves found after each line searched (`Worker::line`), for when
    /// the search starts over: it goes down the same lines first, and what
    /// a state's moves are doesn't depend on the keys.
    played: Mutex<Played>,
    /// The first line found that wins, whatever the keys were then.
    won_line: Mutex<Option<Vec<LineStep>>>,
    /// `Options::check_merges`: the first state met with each key, and the
    /// keys its moves lead to.
    first_met: Mutex<HashMap<Key, (GameState, BTreeSet<Key>)>>,
    merges: Mutex<Merges>,
    /// The states the workers are searching below now, by how many do, when
    /// there are several (`Worker::visit`).
    under_way: Vec<Mutex<HashMap<Key, u32>>>,
}

/// Of each of `STEPS_TOLD`, the steps told from it (`Lookups::not_as_in`)
/// and those the search took to be like it
/// (`Worker::visit`). One that's both, and the search starts over.
#[derive(Clone, Copy, Default)]
struct StepNotes {
    told: [Steps; STEPS_TOLD.len()],
    taken_alike: [Steps; STEPS_TOLD.len()],
}

/// `Shared::played`.
#[derive(Default)]
struct Played {
    after: HashMap<Key, FoundMoves>,
    moves: usize,
}

/// The moves found in a state, without the states they lead to, and what
/// couldn't be enumerated.
#[derive(Clone)]
struct FoundMoves {
    moves: Vec<Move>,
    gaps: Gaps,
}

impl Shared {
    /// `moves` in `s`, the state after the line hashed `line`.
    ///
    /// What was looked up to find them the first time is in the keys by the
    /// time they're found here: notes go to `left_out` before, and from
    /// there to the keys before the search starts over.
    fn moves_after(&self, line: Key, s: &GameState, watch: &Watch, gaps: &mut Gaps) -> Vec<Move> {
        let before = self
            .played
            .lock()
            .expect("played")
            .after
            .get(&line)
            .cloned();
        if let Some(found) = before {
            gaps.merge(&found.gaps);
            return found.moves;
        }
        let mut missed = Gaps::default();
        let moves = self.moves(s, watch, &mut missed);
        gaps.merge(&missed);
        let mut played = self.played.lock().expect("played");
        if played.moves + moves.len() <= PLAYED_MOVES {
            played.moves += moves.len();
            let bare = |m: &Move| Move {
                action: m.action.clone(),
                applied: None,
                free: m.free,
            };
            let found = FoundMoves {
                moves: moves.iter().map(bare).collect(),
                gaps: missed,
            };
            played.after.insert(line, found);
        }
        moves
    }

    /// The player's moves in `s`, but those `Options::without` leaves out.
    fn moves(&self, s: &GameState, watch: &Watch, gaps: &mut Gaps) -> Vec<Move> {
        Lookups::watch(watch);
        let mut found = moves(s, &self.ctx, gaps);
        if !self.opts.without.is_empty() {
            found.retain(|m| {
                describe(s, &m.action)
                    .is_none_or(|w| !self.opts.without.iter().any(|x| w.contains(x.as_str())))
            });
        }
        self.noted();
        found
    }

    /// Whether what was looked up since the last time is in the keys; if
    /// not, the search stops, to start over.
    fn noted(&self) {
        let mut looked_up = Lookups::take();
        let told = std::mem::take(&mut looked_up.not_as_in);
        let mut wrong = false;
        if told != [Steps::NONE; STEPS_TOLD.len()] {
            let mut steps = self.steps.lock().expect("steps");
            for (i, told) in told.into_iter().enumerate() {
                steps.told[i] = steps.told[i].with(told);
                wrong |= steps.taken_alike[i].meets(told);
            }
        }
        if wrong {
            self.start_over(looked_up);
        } else {
            self.looked_up(looked_up);
        }
    }

    /// The part of `under_way` that `k` is in, if several workers search.
    fn under_way(&self, k: Key) -> Option<std::sync::MutexGuard<'_, HashMap<Key, u32>>> {
        let several = self.opts.threads > 1 && !self.opts.inline;
        several.then(|| {
            let part = (k >> 64) as usize % self.under_way.len();
            self.under_way[part].lock().expect("under way")
        })
    }

    /// The keys must keep what these look up; if they don't, the search
    /// stops, to start over.
    fn looked_up(&self, looked_up: Lookups) {
        if !self.position.keep.covers(looked_up) {
            self.start_over(looked_up);
        }
    }

    /// Stops the search, to start over with what these look up kept too.
    fn start_over(&self, looked_up: Lookups) {
        let mut left_out = self.left_out.lock().expect("left out");
        *left_out = left_out.with(looked_up);
        self.widen.store(true, Ordering::Relaxed);
        self.stop.store(true, Ordering::Relaxed);
    }

    /// Whether nothing was told apart between `before` and `step`, so far.
    fn alike(&self, before: Step, step: Step) -> bool {
        let steps = self.steps.lock().expect("steps");
        step_told(before).is_some_and(|i| !steps.told[i].has(step))
    }
    /// The same; if so, the search counts on it from now on.
    fn take_alike(&self, before: Step, step: Step) -> bool {
        let mut steps = self.steps.lock().expect("steps");
        let Some(i) = step_told(before).filter(|i| !steps.told[*i].has(step)) else {
            return false;
        };
        steps.taken_alike[i] = steps.taken_alike[i].with(Steps::of(step));
        true
    }

    /// A state's key in the table.
    fn key(&self, s: &GameState) -> Key {
        self.position.key(s)
    }
    /// The key of a state that a move led to from the one `watch` is of,
    /// and what it leaves out. If it keeps what that one's left out, so must
    /// that one's: noted.
    fn next_key(&self, watch: &Watch, next: &GameState) -> (Key, LeftOut) {
        let (k, left_out) = self.position.key_and_left_out(next);
        if left_out.brings_back(watch) {
            self.looked_up(Lookups {
                as_they_left: true,
                ..Lookups::NONE
            });
        }
        (k, left_out)
    }
    /// What needn't be noted of what's looked up from `s` on.
    fn watch(&self, s: &GameState) -> Watch {
        let (_, left_out) = self.position.key_and_left_out(s);
        self.position.watch(s, left_out)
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
    fn get(&self, k: Key) -> Option<(bool, bool, Unlike)> {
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
    position: Position,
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
        self.known(self.position.key(s))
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
    /// Steps passed over, or searched only by passing, since all that could
    /// be done in them could have been done the phase before.
    pub skipped: u64,
    /// How many times the search started over with keys that keep more, and
    /// how many of the nodes were searched since the last time.
    pub widened: u64,
    pub nodes_since: u64,
    /// What the keys kept in the end, of what they leave out if they can.
    #[serde(skip)]
    pub kept: Lookups,
    /// `Options::check_merges`.
    pub merges: Merges,
}

impl Search {
    pub fn new(start: GameState, opts: Options) -> Search {
        let ctx = Context::of(&start);
        let position = Position {
            canon: ctx.canon,
            keep: Lookups::NONE,
        };
        let root = position.key(&start);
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
                skipped: AtomicU64::new(0),
                position,
                left_out: Mutex::new(Lookups::NONE),
                widen: AtomicBool::new(false),
                steps: Mutex::new(StepNotes::default()),
                played: Mutex::new(Played::default()),
                won_line: Mutex::new(None),
                first_met: Mutex::new(HashMap::new()),
                merges: Mutex::new(Merges::default()),
                under_way: (0..64).map(|_| Mutex::default()).collect(),
            },
        }
    }

    /// The keys keep what was looked up too, and the search starts over:
    /// what it settled so far may be of states that only seemed the same.
    pub fn widen(&mut self) {
        let sh = &mut self.shared;
        let more = std::mem::take(sh.left_out.get_mut().expect("left out"));
        sh.position.keep = sh.position.keep.with(more);
        sh.ctx.events = sh.position.keep.kinds;
        sh.table = Table::new(sh.opts.table_bytes, sh.position.key(&sh.start));
        *sh.gaps.get_mut().expect("gaps") = Gaps::default();
        sh.opponent_asked.get_mut().expect("asked").clear();
        sh.found.get_mut().expect("found").clear();
        sh.first_met.get_mut().expect("first met").clear();
        *sh.merges.get_mut().expect("merges") = Merges::default();
        sh.steps.get_mut().expect("steps").taken_alike = [Steps::NONE; STEPS_TOLD.len()];
        for part in &mut sh.under_way {
            part.get_mut().expect("under way").clear();
        }
        for flag in [&sh.stop, &sh.won, &sh.widen] {
            flag.store(false, Ordering::Relaxed);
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
    pub fn successors(&self, s: &GameState) -> Vec<(Vec<LineStep>, GameState)> {
        let mut w = Worker::new(&self.shared, 0);
        let mut gaps = Gaps::default();
        let watch = self.shared.watch(s);
        let candidates = self.shared.moves(s, &watch, &mut gaps);
        self.shared.gaps.lock().expect("gaps").merge(&gaps);
        let mut complete = true;
        let mut out = vec![];
        for m in candidates {
            for c in w.children(s, &watch, m, &mut complete) {
                if let Some(state) = c.state() {
                    out.push((c.steps, state));
                }
            }
        }
        out
    }

    /// The key `s` has in this search: for a caller that goes through the
    /// positions itself, with [`Self::follow`].
    pub fn key(&self, s: &GameState) -> Key {
        self.shared.key(s)
    }

    /// The states `make` gives, which follow from `s` ([`Self::successors`],
    /// or a step the caller takes with the engine), each with its key.
    ///
    /// Two states with one key have the same futures, so a caller that goes
    /// through all of them needs only one of the two, as `run` does. That
    /// holds while [`Self::fell_short`] is false: once `make` has looked at
    /// something the keys leave out, the caller has to start over.
    /// A thread that calls this begins with `Lookups::begin`.
    pub fn follow<T>(
        &self,
        s: &GameState,
        make: impl FnOnce() -> Vec<(T, GameState)>,
    ) -> Vec<(T, GameState, Key)> {
        let watch = self.shared.watch(s);
        Lookups::watch(&watch);
        let made = make();
        self.shared.noted();
        made.into_iter()
            .map(|(what, next)| {
                let (k, _) = self.shared.next_key(&watch, &next);
                self.shared.check_fetched(&next);
                (what, next, k)
            })
            .collect()
    }

    /// Whether something looked at what the keys leave out: then those given
    /// so far don't count, and the caller does [`Self::widen`] and starts
    /// over.
    pub fn fell_short(&self) -> bool {
        self.shared.widen.load(Ordering::Relaxed)
    }

    /// `run`, keeping what the search settled about each state.
    ///
    /// The keys begin by leaving out all that `position` says can be. When
    /// a worker looks up something they leave out, the search starts over
    /// with keys that keep it: they only ever keep more, so it ends, and
    /// then everything it did depended on nothing its keys leave out.
    pub fn run_keep(mut self) -> Finished {
        self.shared.t0 = Clock::start(self.shared.opts.time_limit);
        let (mut widened, mut nodes_before) = (0, 0);
        loop {
            self.search_once();
            let sh = &self.shared;
            let truncated = sh.truncated.lock().expect("truncated").is_some();
            // A win found is one whatever the keys were.
            let done = sh.opts.first_win && sh.won_line.lock().expect("won").is_some();
            if truncated || done || !sh.widen.load(Ordering::Relaxed) {
                break;
            }
            widened += 1;
            nodes_before = sh.nodes.load(Ordering::Relaxed);
            self.widen();
        }
        self.report(widened, nodes_before)
    }

    /// Runs the workers until the start is settled, or they have to stop.
    fn search_once(&self) {
        let shared = &self.shared;
        let start = shared.start.clone();
        let root = shared.key(&start);
        let threads = shared.opts.threads.max(1);
        let work = move |id: usize, start: GameState| {
            Lookups::begin();
            let mut w = Worker::new(shared, id);
            if w.hunter {
                if w.deepens {
                    w.deepen(&start, root);
                } else {
                    w.hunt(&start, root);
                }
                // A win is known, or was hunted long enough: what's left is
                // to search every line, which the hunter joins.
                if !shared.stop.load(Ordering::Relaxed) {
                    w.hunter = false;
                    w.path.clear();
                    w.on_path.clear();
                    w.search(start, root);
                    shared.stop.store(true, Ordering::Relaxed);
                }
            } else {
                w.search(start, root);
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
    }

    fn report(self, widened: u64, nodes_before: u64) -> Finished {
        let position = self.shared.position;
        let root = position.key(&self.shared.start);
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
        // One found before the search started over and not since.
        let won_line = self.shared.won_line.into_inner().expect("won line");
        if sigs_found.is_empty()
            && let Some((words, cards)) = won_line
                .as_ref()
                .and_then(|l| prefix_words(&self.shared.start, l))
        {
            found_cards.extend(cards);
            let mut sig = words.clone();
            sig.sort();
            sigs_found.push((sig, words));
            sig_trunc = true;
        }
        sigs_found.sort();
        let win = entry.win || won_line.is_some();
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
        // (Stopped by a limit before it could start over.)
        let settled = !self.shared.widen.load(Ordering::Relaxed);
        let exhaustive = entry.complete
            && settled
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
            widened,
            kept: position.keep,
            nodes_since: self.shared.nodes.load(Ordering::Relaxed) - nodes_before,
            merges: self.shared.merges.into_inner().expect("merges"),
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
            skipped: self.shared.skipped.load(Ordering::Relaxed),
        };
        Finished {
            report,
            table,
            position,
        }
    }
}

struct Worker<'a> {
    shared: &'a Shared,
    id: usize,
    /// The states on the worker's line, and each one's depth.
    on_path: HashMap<Key, usize>,
    /// States no win was found from but by lines cut where they went back
    /// to a state on the line, with the depth of the first such state: they
    /// stand or fall with it (`visit`).
    unsettled: Vec<Key>,
    /// That depth (`Found::cut_at`), and what else was found.
    unsettled_at: HashMap<Key, Found>,
    rng: u64,
    /// A hunting worker (`hunt`): it plays random lines from the start
    /// instead of searching exhaustively.
    hunter: bool,
    /// The line so far: the steps from the start.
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

/// What the search found from a state.
#[derive(Clone, Copy, Debug)]
struct Found {
    win: bool,
    /// Every line was searched.
    complete: bool,
    /// The depth of the first state on the line that lines from it were cut
    /// at (`usize::MAX`: none).
    cut_at: usize,
    unlike: Unlike,
}

impl Found {
    const LOST: Found = Found {
        win: false,
        complete: true,
        cut_at: usize::MAX,
        unlike: Unlike {
            combat: false,
            end: false,
        },
    };
    /// It wasn't searched.
    const NOTHING: Found = Found {
        complete: false,
        ..Found::LOST
    };
}

/// A state a move leads to, to search from.
struct Next {
    state: GameState,
    key: Key,
    left_out: LeftOut,
    steps: Vec<LineStep>,
    /// Only by passing (`Worker::visit`).
    only_pass: bool,
}

/// What's found so far of a state from those its moves lead to.
struct SoFar {
    entry: Entry,
    /// `Found::cut_at`.
    cut_at: usize,
    /// What's `Unlike` below, in the same step.
    below: Unlike,
}

/// How a step begins (`Worker::as_before`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum As {
    /// As the step before it was left.
    Before,
    /// But for mana left over, which would have gone as this step ends.
    ButForMana,
    Changed,
}

/// Whether the player can act, with nothing on the stack and nothing to
/// decide.
fn at_rest(s: &GameState) -> bool {
    s.pending.is_none() && s.stack.is_empty() && s.priority == Some(YOU)
}

/// Whether all that can be done in `step`, which comes right after `before`,
/// can be done in `before` as well, if nothing tells them apart.
fn follows(before: Step, step: Step) -> bool {
    match step {
        Step::BeginningOfCombat | Step::End => before.is_main(),
        Step::EndOfCombat => before == Step::CombatDamage,
        _ => false,
    }
}

/// Whether the turn is over but for the cleanup step once this step ends.
fn last_step(s: &GameState) -> bool {
    let t = &s.turn;
    t.extra_steps.is_empty()
        && t.phases_after.is_empty()
        && t.phases_after_main_phase.is_empty()
        && t.extra_combat_phases == 0
        && !t.lone_step_phase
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
            on_path: HashMap::new(),
            unsettled: vec![],
            unsettled_at: HashMap::new(),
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
            if self.hunted() {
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
                        self.won();
                        break;
                    }
                    Outcome::Lost => break,
                    Outcome::Playing => {}
                }
                if let Some((win, complete, _)) = self.shared.get(k) {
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
            if self.stopped() || self.hunted() {
                return;
            }
            // `failed` is kept: a state that failed with a budget fails
            // with any smaller one, in this round as in the last.
            self.path.clear();
            self.on_path.clear();
            let found = self.deepen_from(start.clone(), root, budget);
            if found {
                return;
            }
        }
    }

    /// `deepen` below `s` (keyed `k`) with `budget` actions left: whether
    /// it found a win.
    fn deepen_from(&mut self, s: GameState, k: Key, budget: u32) -> bool {
        if self.stopped() || self.hunted() {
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
                self.won();
                return true;
            }
            Outcome::Lost => return false,
            Outcome::Playing => {}
        }
        if let Some((win, complete, _)) = self.shared.get(k) {
            if win {
                self.found(k);
                return true;
            }
            if complete {
                return false;
            }
        }
        if self.failed.get(&k).is_some_and(|b| *b >= budget)
            || self.on_path.contains_key(&k)
            || self.on_path.len() >= self.shared.opts.max_depth
        {
            return false;
        }
        self.shared.nodes.fetch_add(1, Ordering::Relaxed);
        // No action left to take by choice, and nothing to decide: the only
        // move is to pass (the rest needn't be generated).
        let watch = self.shared.watch(&s);
        let candidates = if budget == 0 && s.pending.is_none() {
            if s.priority != Some(YOU) {
                return false;
            }
            vec![Move::pass()]
        } else {
            let mut gaps = Gaps::default();
            let mut c = self.shared.moves(&s, &watch, &mut gaps);
            // Each deepening hunter in its own order.
            for i in (1..c.len()).rev() {
                let j = (self.next_rand() % (i as u64 + 1)) as usize;
                c.swap(i, j);
            }
            order_moves(&s, &mut c);
            c
        };
        self.on_path.insert(k, self.on_path.len());
        let mut seen: BTreeSet<Key> = BTreeSet::new();
        let mut won = false;
        // The children within the budget, the most damage dealt and
        // threatened first (`threat`; ties in the moves' order).
        let mut children: Vec<(Child, Key, i32, u32)> = vec![];
        for m in candidates {
            let cost = budget_cost(&s, &m.action);
            if cost > budget || self.repeats(&m) {
                continue;
            }
            let mut complete = true;
            for c in self.children(&s, &watch, m, &mut complete) {
                let Some(child) = c.state() else { continue };
                let (ck, _) = self.shared.next_key(&watch, &child);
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
        let watch = self.shared.watch(s);
        let candidates = self.shared.moves(s, &watch, &mut gaps);
        let mut complete = true;
        let mut seen: BTreeSet<Key> = BTreeSet::new();
        let mut out = vec![];
        for m in candidates {
            for child in self.children(s, &watch, m, &mut complete) {
                let Some(state) = child.state() else { continue };
                let (ck, _) = self.shared.next_key(&watch, &state);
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

    /// Whether it's a free activation done `FREE_REPEATS` times on the line.
    fn repeats(&self, m: &Move) -> bool {
        let ability = |a: &GameAction| match a {
            GameAction::ActivateAbility {
                source, ability, ..
            } => Some((*source, *ability)),
            _ => None,
        };
        m.free
            && self
                .path
                .iter()
                .flatten()
                .filter(|step| match step {
                    LineStep::Action(a) => ability(a) == ability(&m.action),
                    LineStep::Order { .. } => false,
                })
                .count()
                >= FREE_REPEATS
    }

    /// The hash of the line so far.
    fn line(&self) -> Key {
        let steps = serde_json::to_vec(&self.path).expect("a line's steps");
        crate::canon::hash(&steps)
    }

    /// The line here is won.
    fn won(&self) {
        self.shared.won.store(true, Ordering::Relaxed);
        self.shared
            .won_line
            .lock()
            .expect("won line")
            .get_or_insert_with(|| self.path.iter().flatten().cloned().collect());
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

    /// Whether a hunter is to search exhaustively now: a win is found, or
    /// it's been long enough.
    fn hunted(&self) -> bool {
        let sh = self.shared;
        sh.won.load(Ordering::Relaxed) || sh.t0.elapsed() > HUNT_FOR.min(sh.opts.time_limit / 4)
    }

    /// Searches every line from the start (keyed `root`).
    fn search(&mut self, start: GameState, root: Key) {
        let (_, left_out) = self.shared.position.key_and_left_out(&start);
        self.visit(start, root, left_out, false);
    }

    /// Searches from `s` (keyed `k`, which leaves out how `left_out` were).
    ///
    /// Lines through a state already on the line are cut there: a line
    /// needn't go round. So with no win found below, what's known of `s` is
    /// that it wins only if that state does by another way; it's settled
    /// with the first such state on the line (as in Tarjan's search for
    /// strongly connected components): if every line from that one was
    /// searched and none wins, none from here does either.
    ///
    /// The end step and the beginning of combat after a main phase, and the
    /// end of combat after the combat damage step, if they begin as it was
    /// left ([`Self::as_before`]) and nothing tells them from it
    /// (`Shared::alike`), offer nothing it didn't (rule 12 in the crate's
    /// documentation):
    ///
    /// - In the end step, the turn's last, all that can be done could have
    ///   been done in the main phase, where every line but the one that
    ///   passes has been searched by then: it's searched only if one wins.
    /// - What's done at the beginning of combat leads to the same attack as
    ///   when it's done in the main phase, if that step begins as the main
    ///   phase was left from every state reached there. So with no win by
    ///   that, all that's searched is to pass (`only_pass`), unless that
    ///   wins. So it is with the end of combat, the combat damage step
    ///   before it and what comes after.
    fn visit(&mut self, s: GameState, k: Key, left_out: LeftOut, mut only_pass: bool) -> Found {
        // Every state is searched once: a state found again (by another
        // order of the same actions, or by another worker) has the same
        // lines ahead.
        if let Some((win, complete, unlike)) = self.shared.get(k) {
            if win {
                self.found(k);
            }
            if self.shared.opts.check_merges > 0 {
                self.check_merge(&s, k);
            }
            return Found {
                win,
                complete,
                unlike,
                ..Found::LOST
            };
        }
        if let Some(depth) = self.on_path.get(&k) {
            self.shared.cycle_cuts.fetch_add(1, Ordering::Relaxed);
            return Found {
                cut_at: *depth,
                ..Found::LOST
            };
        }
        if let Some(found) = self.unsettled_at.get(&k) {
            return *found;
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
                self.won();
                return Found {
                    win: true,
                    ..Found::LOST
                };
            }
            // Not kept in the table: judging it again costs nothing.
            Outcome::Lost => return Found::LOST,
            Outcome::Playing => {}
        }
        if self.stopped() {
            return Found::NOTHING;
        }
        if self.on_path.len() >= self.shared.opts.max_depth {
            self.shared.gaps.lock().expect("gaps").add(format!(
                "a line longer than {} steps",
                self.shared.opts.max_depth
            ));
            return Found::NOTHING;
        }
        self.shared.nodes.fetch_add(1, Ordering::Relaxed);
        self.expansions += 1;
        let expansions_before = self.expansions;
        let depth = self.on_path.len();
        self.on_path.insert(k, depth);
        if let Some(mut now) = self.shared.under_way(k) {
            *now.entry(k).or_insert(0) += 1;
        }
        let unsettled_before = self.unsettled.len();
        self.shared
            .max_depth
            .fetch_max(self.on_path.len() as u64, Ordering::Relaxed);
        let mut so_far = SoFar {
            entry: Entry {
                complete: true,
                ..Entry::default()
            },
            cut_at: usize::MAX,
            below: Unlike::default(),
        };
        // A main phase, or the combat damage step, that could be left.
        let leaving = step_told(s.turn.step).is_some() && at_rest(&s);
        let mut unlike = Unlike {
            combat: false,
            end: leaving && s.turn.step.is_main() && !last_step(&s),
        };
        let mut passed = false;
        let mut seen: BTreeSet<Key> = BTreeSet::new();
        let mut stopped = false;
        // Whether `seen` lacks some state a move leads to.
        let mut partly = only_pass;
        let watch = self.shared.position.watch(&s, left_out);
        let mut candidates = if only_pass {
            vec![Move::pass()]
        } else {
            self.candidates(&s, &watch, &mut so_far.entry)
        };
        let mut held = 0;
        // Those another worker is searching from, for last: by then it may
        // have settled them.
        let mut later: Vec<Next> = vec![];
        'all: loop {
            held += self.hold(&mut candidates);
            for m in std::mem::take(&mut candidates) {
                if m.applied.is_some() && held > 0 {
                    held -= 1;
                    self.held -= 1;
                }
                if self.repeats(&m) {
                    self.shared.gaps.lock().expect("gaps").add(format!(
                        "a free ability activated more than {FREE_REPEATS} times on a line"
                    ));
                    so_far.entry.complete = false;
                    partly = true;
                    continue;
                }
                let passes = matches!(m.action, GameAction::PassPriority { .. });
                // Leaving the step asks what the rest came to.
                if leaving && passes && self.search_all(&s, &mut later, &mut so_far) {
                    stopped = true;
                    break 'all;
                }
                for c in self.children(&s, &watch, m, &mut so_far.entry.complete) {
                    let Some(child) = c.state() else { continue };
                    let steps = c.steps;
                    let (ck, left_out) = {
                        let _t = crate::prof::time(8);
                        self.shared.next_key(&watch, &child)
                    };
                    self.shared.check_fetched(&child);
                    let mut then_only_pass = false;
                    if leaving && passes {
                        passed = true;
                        let step = child.turn.step;
                        let asked = !self.shared.opts.all_steps
                            && follows(s.turn.step, step)
                            && self.shared.alike(s.turn.step, step);
                        let begins = match asked {
                            true => self.as_before(&s, k, &child),
                            false => As::Changed,
                        };
                        let nothing_new = |shared: &Shared| {
                            begins == As::Before
                                && !so_far.entry.win
                                && so_far.entry.complete
                                && shared.take_alike(s.turn.step, step)
                        };
                        if step == Step::End {
                            if !unlike.with(so_far.below).end && nothing_new(self.shared) {
                                self.shared.skipped.fetch_add(1, Ordering::Relaxed);
                                seen.insert(ck);
                                continue;
                            }
                        } else {
                            unlike.combat |= begins == As::Changed;
                            then_only_pass =
                                !unlike.with(so_far.below).combat && nothing_new(self.shared);
                        }
                    }
                    if !seen.insert(ck) {
                        continue;
                    }
                    let elsewhere = !self.on_path.contains_key(&ck)
                        && !(leaving && passes)
                        && (self.shared.under_way(ck)).is_some_and(|now| now.contains_key(&ck));
                    let next = Next {
                        state: child,
                        key: ck,
                        left_out,
                        steps,
                        only_pass: then_only_pass,
                    };
                    if elsewhere {
                        later.push(next);
                    } else if self.search_next(&s, next, &mut so_far) {
                        stopped = true;
                        break 'all;
                    }
                }
            }
            if self.search_all(&s, &mut later, &mut so_far) {
                stopped = true;
                break;
            }
            if !(only_pass && so_far.entry.win) {
                break;
            }
            // Passing wins: so may the rest.
            only_pass = false;
            candidates = self.candidates(&s, &watch, &mut so_far.entry);
        }
        let SoFar {
            mut entry,
            mut cut_at,
            below,
        } = so_far;
        if only_pass && !entry.win {
            // The rest doesn't win if what was found of the step before
            // stands, the state before this one on the line.
            self.shared.skipped.fetch_add(1, Ordering::Relaxed);
            cut_at = cut_at.min(depth - 1);
        }
        // (Not left: nothing's known of what comes after.)
        unlike.combat |= leaving && !passed;
        entry.unlike = unlike.with(below);
        self.on_path.remove(&k);
        if let Some(mut now) = self.shared.under_way(k)
            && let Some(by) = now.get_mut(&k)
        {
            *by -= 1;
            if *by == 0 {
                now.remove(&k);
            }
        }
        // Moves left unsearched (stopped): their states are dropped.
        self.held -= held;
        if stopped && !entry.win {
            // Cut short: nothing is known here.
            return Found::NOTHING;
        }
        if stopped {
            entry.complete = false;
        }
        entry.work = u32::try_from(self.expansions - expansions_before + 1).unwrap_or(u32::MAX);
        if self.shared.opts.check_merges > 0 && !stopped && !partly {
            let mut first = self.shared.first_met.lock().expect("first met");
            if first.len() < CHECKED_STATES {
                first.entry(k).or_insert((s, seen));
            }
        }
        let mut found = Found {
            win: entry.win,
            complete: entry.complete,
            cut_at,
            unlike: entry.unlike,
        };
        if cut_at < depth {
            if entry.win {
                entry.looped = true;
                self.shared.put(k, entry);
            } else {
                self.unsettled.push(k);
                self.unsettled_at.insert(k, found);
            }
            return found;
        }
        // The states below that stand or fall with this one.
        for below in self.unsettled.split_off(unsettled_before) {
            let at = self.unsettled_at.remove(&below);
            if let Some(at) = at
                && !entry.win
            {
                self.shared.put(
                    below,
                    Entry {
                        complete: entry.complete && at.complete,
                        // Its lines may go on through this one.
                        unlike: at.unlike.with(entry.unlike),
                        work: 1,
                        ..Entry::default()
                    },
                );
            }
        }
        self.shared.put(k, entry);
        found.cut_at = usize::MAX;
        found
    }

    /// `search_next`, each of `later`.
    fn search_all(&mut self, s: &GameState, later: &mut Vec<Next>, so_far: &mut SoFar) -> bool {
        (later.drain(..)).any(|next| self.search_next(s, next, so_far))
    }

    /// Searches from a state a move from `s` leads to. Whether the search
    /// was stopped.
    fn search_next(&mut self, s: &GameState, next: Next, so_far: &mut SoFar) -> bool {
        let Next {
            state,
            key,
            left_out,
            steps,
            only_pass,
        } = next;
        self.path.push(steps.clone());
        let same_step = (state.turn.number, state.turn.step) == (s.turn.number, s.turn.step);
        let found = self.visit(state, key, left_out, only_pass);
        self.path.pop();
        so_far.cut_at = so_far.cut_at.min(found.cut_at);
        if same_step {
            so_far.below = so_far.below.with(found.unlike);
        }
        if !found.complete {
            so_far.entry.complete = false;
        }
        if found.win {
            so_far.entry.win = true;
            let cards: Vec<String> = steps
                .iter()
                .filter_map(|st| match st {
                    LineStep::Action(a) => Some(cards_named(s, a)),
                    _ => None,
                })
                .flatten()
                .collect();
            so_far.entry.edges.push(Edge {
                words: signature_words(s, &steps),
                cards,
                child: key,
            });
        }
        self.shared.stop.load(Ordering::Relaxed)
    }

    /// The moves from `s`, in the order they're searched.
    fn candidates(&mut self, s: &GameState, watch: &Watch, entry: &mut Entry) -> Vec<Move> {
        let mut gaps = Gaps::default();
        let mut moves = self.shared.moves_after(self.line(), s, watch, &mut gaps);
        if !gaps.is_empty() {
            self.shared.gaps.lock().expect("gaps").merge(&gaps);
            entry.complete = false;
        }
        // Workers after the first spread out: each its own order.
        if self.id > 0 {
            for i in (1..moves.len()).rev() {
                let j = (self.next_rand() % (i as u64 + 1)) as usize;
                moves.swap(i, j);
            }
        }
        order_moves(s, &mut moves);
        moves
    }

    /// How many applied states `moves` hold, within the worker's bound: past
    /// it, none.
    fn hold(&mut self, moves: &mut [Move]) -> usize {
        let held = moves.iter().filter(|m| m.applied.is_some()).count();
        if self.held + held > HELD_STATES {
            for m in moves {
                m.applied = None;
            }
            return 0;
        }
        self.held += held;
        held
    }

    /// Whether the step `next` begins just as the step of `s` (keyed
    /// `k`) was left.
    fn as_before(&self, s: &GameState, k: Key, next: &GameState) -> As {
        if !at_rest(next) {
            return As::Changed;
        }
        let pool = |s: &GameState| s.players.iter().map(|p| p.mana_pool.clone()).collect();
        let (before, after): (Vec<_>, Vec<_>) = (pool(s), pool(next));
        let mut back = next.clone();
        back.turn.step = s.turn.step;
        for (p, pool) in back.players.iter_mut().zip(&before) {
            p.mana_pool = pool.clone();
        }
        if self.shared.key(&back) != k {
            return As::Changed;
        }
        if before == after {
            return As::Before;
        }
        // The mana left over is gone. Kept until this step, it would go as
        // the step ends: if what follows is the same, that was all.
        let mut kept = back;
        kept.turn.step = next.turn.step;
        Lookups::watch(&self.shared.watch(next));
        let then = |s: &GameState| {
            let next = apply(s, GameAction::pass(YOU), &flags()).ok()?;
            Some(self.shared.key(&next))
        };
        match (then(&kept), then(next)) {
            (Some(a), Some(b)) if a == b => As::ButForMana,
            _ => As::Changed,
        }
    }

    /// `Options::check_merges`: `s`, met again as `k`, against the state
    /// first met so.
    fn check_merge(&mut self, s: &GameState, k: Key) {
        let first = {
            let met = self.shared.first_met.lock().expect("first met");
            let Some(first) = met.get(&k) else { return };
            first.clone()
        };
        if crate::canon::key(&first.0) == crate::canon::key(s) {
            return;
        }
        let met = {
            let mut m = self.shared.merges.lock().expect("merges");
            m.met += 1;
            m.met
        };
        if !(met - 1).is_multiple_of(self.shared.opts.check_merges) {
            return;
        }
        let mut complete = true;
        let mut keys = BTreeSet::new();
        let watch = self.shared.watch(s);
        for m in self.shared.moves(s, &watch, &mut Gaps::default()) {
            // Left out for the line that led here, not for the state.
            if self.repeats(&m) {
                return;
            }
            for c in self.children(s, &watch, m, &mut complete) {
                keys.extend(
                    c.state()
                        .map(|child| self.shared.next_key(&watch, &child).0),
                );
            }
        }
        let mut m = self.shared.merges.lock().expect("merges");
        m.checked += 1;
        if keys != first.1 {
            m.wrong += 1;
            if m.pairs.len() < 5 {
                m.pairs.push((first.0, s.clone()));
            }
        }
    }

    /// The states a move leads to: the move applied (with the opponent's
    /// answers and the deadline), and every order of the player's triggered
    /// abilities that went on the stack together, and every order of
    /// replacement effects where the engine says it matters.
    fn children(
        &mut self,
        s: &GameState,
        watch: &Watch,
        m: Move,
        complete: &mut bool,
    ) -> Vec<Child> {
        Lookups::watch(watch);
        let out = self.led_to(s, m, complete);
        self.shared.noted();
        out
    }

    fn led_to(&mut self, s: &GameState, m: Move, complete: &mut bool) -> Vec<Child> {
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
