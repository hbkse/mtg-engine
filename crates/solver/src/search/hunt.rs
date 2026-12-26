//! Hunting for a win in positions too big to search: a hunter plays the
//! position over and over, game after game, and learns from its best ones
//! what to try. It proves nothing. What it finds is real: it plays by the
//! same moves and the same replay rule as the search.
//!
//! One game in five picks each move by chance, by weights that start equal
//! and move towards the best game so far: nested rollout policy adaptation
//! (Rosin, "Nested Rollout Policy Adaptation for Monte Carlo Tree Search",
//! 2011). That finds good games fast, and then plays much the same ones.
//! The others change a move or two of the best game (played earlier or
//! later, left out, another one put in, or something else done at one
//! point), follow what's left of it as far as it still can be played, and
//! keep the new one if it's as good, or by chance if it's a little worse.
//!
//! A game is as good as it brought the opponent near to losing. States from
//! which every line was played are never gone back to, so no game is played
//! twice.

use std::cell::{Cell, RefCell};
use std::hash::{DefaultHasher, Hash, Hasher};

use super::*;

/// Of the games, how many learn: the others change the best one.
const LEARN: f64 = 0.2;
/// Games in a round of learning, and rounds until it starts afresh.
const ROUND: usize = 25;
/// How much likelier (as an exponent) passing is than any other move before
/// anything is learned.
const PASS: f64 = -0.5;
/// How much of the way to the opponent's loss a changed game may give up,
/// on average, and still be kept.
const GIVE_UP: f64 = 0.05;
/// How likely it is that yet another change is made.
const ANOTHER: f64 = 0.4;
/// After this many changed games without a better one, the next begin with
/// the best game learned lately.
const STUCK: usize = 300;
/// No game is longer.
const LONGEST: usize = 150;
/// Words of moves met that are kept, to put into games.
const WORDS: usize = 100_000;
/// About what a state a hunter keeps takes.
const STATE_BYTES: usize = 50_000;
/// A hunter that takes turns with the exhaustive search expands about as
/// many states as that did, this many at a time.
pub(super) const TURN: u64 = 50;

/// A move in words, hashed: moves alike in different states have the same.
type Word = u64;

/// Where a move leads.
enum To {
    /// Not tried yet.
    Untried(Box<Move>),
    State(Child, Key),
    /// It can't be played, it loses at once, or another way leads there.
    Nowhere,
}

struct Way {
    to: To,
    word: Word,
    pass: bool,
}

/// A state a hunter expanded, and the ways on from it.
struct Spot {
    ways: RefCell<Vec<Way>>,
    watch: Watch,
    /// The last game through it.
    game: Cell<u64>,
}

impl Spot {
    /// Whether every line from here was played.
    fn exhausted(&self, dead: &HashSet<Key>) -> bool {
        self.ways.borrow().iter().all(|w| match &w.to {
            To::Untried(_) => false,
            To::State(_, k) => dead.contains(k),
            To::Nowhere => true,
        })
    }

    /// How many states it holds.
    fn states(&self) -> usize {
        let holds = |w: &&Way| match &w.to {
            To::Untried(m) => m.applied.is_some(),
            To::State(..) => true,
            To::Nowhere => false,
        };
        self.ways.borrow().iter().filter(holds).count()
    }
}

/// A choice made in a game: the ways there were (their words, and whether
/// each passes), and the one taken.
#[derive(Clone)]
struct Choice {
    open: Vec<(Word, bool)>,
    taken: usize,
}

/// A game played, and how near it came to a win (1: there).
#[derive(Clone)]
struct Game {
    near: f64,
    choices: Vec<Choice>,
}

type Weights = HashMap<Word, f64>;

fn weight(weights: &Weights, (word, pass): (Word, bool)) -> f64 {
    let learned = weights.get(&word).copied().unwrap_or(0.0);
    (learned + if pass { PASS } else { 0.0 }).exp()
}

/// Moves the weights towards the choices of `game`.
fn learn(weights: &mut Weights, game: &Game) {
    let mut change = Weights::new();
    for Choice { open, taken } in &game.choices {
        *change.entry(open[*taken].0).or_default() += 1.0;
        let odds: Vec<f64> = open.iter().map(|w| weight(weights, *w)).collect();
        let all: f64 = odds.iter().sum();
        for ((word, _), odds) in open.iter().zip(&odds) {
            *change.entry(*word).or_default() -= odds / all;
        }
    }
    for (word, by) in change {
        *weights.entry(word).or_default() += by;
    }
}

/// A level of the learning: its weights, its best game, and how many it has
/// had since it began (at the upper level, rounds).
#[derive(Default)]
struct Level {
    weights: Weights,
    best: Option<Game>,
    played: usize,
}

/// What a hunter learned, which holds whatever the keys leave out.
pub(super) struct Learned {
    rng: u64,
    games: u64,
    round: Level,
    rounds: Level,
    /// The game that's changed: how near it came, and its moves.
    now: Option<(f64, Vec<Word>)>,
    /// The nearest a changed game came, and how many since then.
    nearest: f64,
    since: usize,
    /// Words of moves met.
    words: Vec<Word>,
    /// Whether mana abilities are activated on their own. That's seldom any
    /// use, and takes long to work out: so only every other time the
    /// learning starts afresh.
    floats: bool,
}

impl Learned {
    pub(super) fn new(seed: u64, worker: usize) -> Learned {
        let mut rng = DefaultHasher::new();
        (seed, worker).hash(&mut rng);
        Learned {
            rng: rng.finish() | 1,
            games: 0,
            round: Level::default(),
            rounds: Level::default(),
            now: None,
            nearest: 0.0,
            since: 0,
            words: vec![],
            floats: false,
        }
    }

    /// Between 0 and 1.
    fn chance(&mut self) -> f64 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng >> 11) as f64 / (1u64 << 53) as f64
    }

    /// One of `n`.
    fn one_of(&mut self, n: usize) -> usize {
        ((self.chance() * n as f64) as usize).min(n - 1)
    }

    /// One of `odds`, each as likely as it says.
    fn one_by(&mut self, odds: &[f64]) -> usize {
        let mut at = self.chance() * odds.iter().sum::<f64>();
        for (i, o) in odds.iter().enumerate() {
            at -= o;
            if at <= 0.0 {
                return i;
            }
        }
        odds.len() - 1
    }

    /// Learns from a game that didn't win. Whether it starts afresh now.
    fn learn(&mut self, game: Game) -> bool {
        let better = |best: &Option<Game>, game: &Game| {
            best.as_ref().is_none_or(|best| game.near >= best.near)
        };
        if better(&self.round.best, &game) {
            self.round.best = Some(game);
        }
        let best = self.round.best.as_ref().expect("a game");
        learn(&mut self.round.weights, best);
        self.round.played += 1;
        if self.round.played < ROUND {
            return false;
        }
        let best = std::mem::take(&mut self.round).best.expect("a game");
        if better(&self.rounds.best, &best) {
            self.rounds.best = Some(best);
        }
        let best = self.rounds.best.as_ref().expect("a game");
        learn(&mut self.rounds.weights, best);
        self.rounds.played += 1;
        if self.rounds.played < ROUND {
            self.round.weights = self.rounds.weights.clone();
            return false;
        }
        self.rounds = Level::default();
        self.floats = !self.floats;
        true
    }

    /// The moves of the game that's changed with one or a few changes, and
    /// at which move, if any, to do something else.
    fn changed(&mut self) -> (Vec<Word>, Option<usize>) {
        let mut moves = self.now.as_ref().map_or(vec![], |(_, m)| m.clone());
        let mut other = None;
        while moves.len() > 1 {
            let at = self.one_of(moves.len());
            match self.one_of(4) {
                0 => {
                    let word = moves.remove(at);
                    let to = self.one_of(moves.len() + 1);
                    moves.insert(to, word);
                }
                1 => {
                    moves.remove(at);
                }
                2 => {
                    let word = self.one_of(self.words.len());
                    moves.insert(at, self.words[word]);
                }
                _ => other = Some(at),
            }
            if self.chance() >= ANOTHER {
                break;
            }
        }
        (moves, other)
    }

    /// Keeps a changed game that didn't win, if it's good enough.
    fn keep(&mut self, game: Game) {
        let less = -GIVE_UP * self.chance().max(f64::MIN_POSITIVE).ln();
        if (self.now.as_ref()).is_none_or(|(near, _)| game.near >= near - less) {
            let moves = game.choices.iter().map(|c| c.open[c.taken].0).collect();
            self.now = Some((game.near, moves));
        }
        self.since += 1;
        if game.near > self.nearest {
            self.nearest = game.near;
            self.since = 0;
        }
        if self.since > STUCK {
            (self.since, self.nearest) = (0, 0.0);
            let words = |g: &Game| g.choices.iter().map(|c| c.open[c.taken].0).collect();
            self.now = self.rounds.best.as_ref().map(|g| (g.near, words(g)));
        }
    }
}

/// How near `s` is to a win from `start`: the part of the opponent's life
/// that's gone, of the poison counters they lack that they have now, or of
/// their library (which alone doesn't lose them the game: it counts little).
fn near(start: &GameState, s: &GameState) -> f64 {
    let (before, now) = (start.player(OPP), s.player(OPP));
    let part = |done: f64, all: f64| done / all.max(1.0);
    let life = part(
        f64::from(before.life) - f64::from(now.life),
        f64::from(before.life),
    );
    let poison = part(
        f64::from(now.poison()) - f64::from(before.poison()),
        10.0 - f64::from(before.poison()),
    );
    let cards = before.library.len() as f64;
    let mill = part(cards - now.library.len() as f64, cards);
    life.max(poison) + 0.1 * mill.max(0.0)
}

/// What a hunter knows of the position, by the keys there are now.
pub(super) struct Hunter {
    pub(super) learned: Learned,
    start: Rc<GameState>,
    root: Key,
    spots: HashMap<Key, Rc<Spot>>,
    /// States the spots hold, and how many they may.
    states: usize,
    most_states: usize,
    /// States from which every line was played.
    dead: HashSet<Key>,
    /// States expanded.
    expanded: u64,
    /// Every line was played.
    done: bool,
}

impl Hunter {
    pub(super) fn new(shared: &Shared, learned: Learned) -> Hunter {
        let workers = shared.opts.threads.max(1);
        Hunter {
            learned,
            start: Rc::new(shared.start.clone()),
            root: shared.key(&shared.start),
            spots: HashMap::new(),
            states: 0,
            most_states: (shared.opts.table_bytes / workers / STATE_BYTES).max(1000),
            dead: HashSet::new(),
            expanded: 0,
            done: false,
        }
    }

    /// Leaves what it learned for when the search starts over.
    pub(super) fn stop(self, shared: &Shared, worker: usize) {
        let mut learned = shared.learned.lock().expect("learned");
        learned.insert(worker, self.learned);
    }

    fn forget(&mut self) {
        self.spots.clear();
        self.states = 0;
        self.dead.clear();
        self.done = false;
    }

    /// Lets go of half the spots, those last played through the longest ago.
    fn let_go(&mut self) {
        let mut games: Vec<u64> = self.spots.values().map(|s| s.game.get()).collect();
        games.sort_unstable();
        let since = games[games.len() / 2];
        self.spots.retain(|_, s| s.game.get() > since);
        self.states = self.spots.values().map(|s| s.states()).sum();
    }
}

/// How a game went.
enum End {
    Won,
    NotWon,
    Stopped,
}

impl Worker<'_> {
    /// Hunts until a win is found, every line was played, the search stops,
    /// or `enough` says so.
    pub(super) fn hunt(&mut self, hunter: &mut Hunter, enough: impl Fn(&Self, &Hunter) -> bool) {
        let path = std::mem::take(&mut self.path);
        while !hunter.done && !self.stopped() && !enough(self, hunter) {
            match self.play(hunter) {
                End::Won => break,
                End::Stopped => break,
                End::NotWon => {}
            }
        }
        self.path = path;
    }

    /// The hunter's turn, in a search that takes turns.
    pub(super) fn take_turn(&mut self) {
        if let Some(mut hunter) = self.hunter.take() {
            let until = hunter.expanded + TURN;
            self.hunt(&mut hunter, |_, h| h.expanded >= until);
            self.next_turn = match hunter.done {
                true => u64::MAX,
                false => self.expansions + TURN,
            };
            self.hunter = Some(hunter);
        }
    }

    /// Plays one game.
    fn play(&mut self, hunter: &mut Hunter) -> End {
        self.path.clear();
        hunter.learned.games += 1;
        let learns = hunter.learned.chance() < LEARN;
        let (plan, other) = match learns {
            true => (vec![], None),
            false => hunter.learned.changed(),
        };
        // How much of the plan is behind.
        let mut done = 0;
        let mut line: Vec<(Rc<GameState>, Key)> = vec![(hunter.start.clone(), hunter.root)];
        let mut taken: Vec<(Rc<Spot>, usize)> = vec![];
        // States all of whose lines go back to one on the line.
        let mut round: HashSet<Key> = HashSet::new();
        // Whether a move was tried here for the first time.
        let mut tried = false;
        loop {
            if self.stopped() {
                return End::Stopped;
            }
            let (s, k) = line.last().expect("the start").clone();
            if outcome(&self.shared.start, &s) == Outcome::Won {
                self.shared.put(k, Entry::won_here());
                self.found(k);
                self.won();
                return End::Won;
            }
            let mut settled = false;
            if let Some((win, complete, _)) = self.shared.get(k) {
                if win {
                    self.found(k);
                    self.shared.won.store(true, Ordering::Relaxed);
                    return End::Won;
                }
                settled = complete;
            }
            let fresh = !settled && !hunter.spots.contains_key(&k);
            let spot = (!settled).then(|| self.spot(hunter, &s, k));
            if self.stopped() {
                return End::Stopped;
            }
            let leads_on = |dead: &HashSet<Key>, key: &Key| {
                !dead.contains(key) && !round.contains(key) && !line.iter().any(|(_, k)| k == key)
            };
            let open: Vec<usize> = spot.as_ref().map_or(vec![], |spot| {
                let ways = spot.ways.borrow();
                let open = |i: &usize| match &ways[*i].to {
                    To::Untried(_) => true,
                    To::State(_, key) => leads_on(&hunter.dead, key),
                    To::Nowhere => false,
                };
                (0..ways.len()).filter(open).collect()
            });
            let Some(spot) = spot.filter(|_| !open.is_empty() && taken.len() < LONGEST) else {
                // The end of this game, or what's known of an earlier one:
                // then it goes on from the state before.
                let long = !open.is_empty();
                match hunter.spots.get(&k) {
                    Some(spot) if !settled && !spot.exhausted(&hunter.dead) => {
                        round.insert(k);
                    }
                    _ => {
                        hunter.dead.insert(k);
                    }
                }
                if fresh || tried || long || taken.is_empty() {
                    hunter.done = taken.is_empty();
                    self.ended(hunter, learns, &s, &line, &taken);
                    return End::NotWon;
                }
                line.pop();
                taken.pop();
                self.path.pop();
                tried = false;
                continue;
            };
            let ways = spot.ways.borrow();
            let planned = if other == Some(taken.len()) || learns {
                None
            } else {
                (done..plan.len()).find_map(|at| {
                    let such = |i: &usize| ways[*i].word == plan[at];
                    let fit: Vec<usize> = open.iter().copied().filter(such).collect();
                    (!fit.is_empty()).then_some((at, fit))
                })
            };
            let i = if let Some((at, fit)) = planned {
                done = at + 1;
                fit[hunter.learned.one_of(fit.len())]
            } else if !learns && other == Some(taken.len()) {
                open[hunter.learned.one_of(open.len())]
            } else {
                let weights = &hunter.learned.round.weights;
                let odds = |i: &usize| weight(weights, (ways[*i].word, ways[*i].pass));
                let odds: Vec<f64> = open.iter().map(odds).collect();
                open[hunter.learned.one_by(&odds)]
            };
            drop(ways);
            tried |= self.try_way(hunter, &s, &spot, i);
            if self.stopped() {
                return End::Stopped;
            }
            let ways = spot.ways.borrow();
            let To::State(child, key) = &ways[i].to else {
                continue;
            };
            if !leads_on(&hunter.dead, key) {
                continue;
            }
            let Some(next) = child.shared_state() else {
                continue;
            };
            self.path.push(child.steps.clone());
            line.push((next, *key));
            drop(ways);
            taken.push((spot, i));
            tried = false;
        }
    }

    /// A game ended in `s` without a win.
    fn ended(
        &self,
        hunter: &mut Hunter,
        learns: bool,
        s: &GameState,
        line: &[(Rc<GameState>, Key)],
        taken: &[(Rc<Spot>, usize)],
    ) {
        // The states on its line from which every line was played now.
        for ((_, k), (spot, _)) in line.iter().zip(taken).rev() {
            if !spot.exhausted(&hunter.dead) {
                break;
            }
            hunter.dead.insert(*k);
        }
        let choice = |(spot, taken): &(Rc<Spot>, usize)| Choice {
            open: (spot.ways.borrow().iter())
                .map(|w| (w.word, w.pass))
                .collect(),
            taken: *taken,
        };
        let game = Game {
            near: near(&self.shared.start, s),
            choices: taken.iter().map(choice).collect(),
        };
        if !learns {
            hunter.learned.keep(game);
        } else if hunter.learned.learn(game) {
            // With other moves than before.
            hunter.forget();
        }
    }

    /// `s` (keyed `k`) with the ways on from it.
    fn spot(&mut self, hunter: &mut Hunter, s: &GameState, k: Key) -> Rc<Spot> {
        let game = hunter.learned.games;
        if let Some(spot) = hunter.spots.get(&k) {
            spot.game.set(game);
            return spot.clone();
        }
        self.shared.nodes.fetch_add(1, Ordering::Relaxed);
        hunter.expanded += 1;
        let watch = self.shared.watch(s);
        // In a step that offers nothing the one before didn't (rule 12 in
        // the crate's documentation) there's only going on.
        let before = match s.turn.step {
            Step::BeginningOfCombat => Some(Step::PrecombatMain),
            Step::EndOfCombat => Some(Step::CombatDamage),
            Step::End => Some(Step::PostcombatMain),
            _ => None,
        };
        let nothing_new =
            at_rest(s) && before.is_some_and(|before| self.shared.alike(before, s.turn.step));
        let moves = if nothing_new {
            vec![Move::pass()]
        } else {
            let floats = hunter.learned.floats;
            (self.shared).moves_with(s, &watch, &mut Gaps::default(), floats)
        };
        let way = |m: Move| {
            let mut word = DefaultHasher::new();
            let pass = matches!(m.action, GameAction::PassPriority { .. });
            (format!("{:?}", s.turn.step), describe(s, &m.action)).hash(&mut word);
            if pass {
                s.stack.len().hash(&mut word);
            }
            Way {
                word: word.finish(),
                pass,
                to: To::Untried(Box::new(m)),
            }
        };
        let ways: Vec<Way> = moves
            .into_iter()
            .filter(|m| !self.repeats(m))
            .map(way)
            .collect();
        let words = &mut hunter.learned.words;
        words.extend(ways.iter().map(|w| w.word));
        words.truncate(WORDS);
        let spot = Rc::new(Spot {
            ways: ways.into(),
            watch,
            game: Cell::new(game),
        });
        if hunter.states > hunter.most_states {
            hunter.let_go();
        }
        hunter.states += spot.states();
        hunter.spots.insert(k, spot.clone());
        spot
    }

    /// Finds where way `i` from `s` leads, if it wasn't tried yet: to one
    /// state for each order of the triggers it puts on the stack, the others
    /// ways of their own. Whether it hadn't been.
    fn try_way(&mut self, hunter: &mut Hunter, s: &GameState, spot: &Spot, i: usize) -> bool {
        let (m, word, pass) = {
            let way = &mut spot.ways.borrow_mut()[i];
            if !matches!(way.to, To::Untried(_)) {
                return false;
            }
            let To::Untried(m) = std::mem::replace(&mut way.to, To::Nowhere) else {
                unreachable!("untried");
            };
            (m, way.word, way.pass)
        };
        let held = spot.states() + usize::from(m.applied.is_some());
        let mut complete = true;
        let children = self.children(s, &spot.watch, *m, &mut complete);
        let mut ways = spot.ways.borrow_mut();
        let mut first = true;
        for child in children {
            let Some(state) = child.shared_state() else {
                continue;
            };
            if outcome(&self.shared.start, &state) == Outcome::Lost {
                continue;
            }
            let (key, _) = self.shared.next_key(&spot.watch, &state);
            if (ways.iter()).any(|w| matches!(&w.to, To::State(_, k) if *k == key)) {
                continue;
            }
            let mut order = DefaultHasher::new();
            word.hash(&mut order);
            for step in &child.steps[1..] {
                crate::describe::describe_step(&child.base, step).hash(&mut order);
            }
            let word = match child.steps.len() {
                1 => word,
                _ => order.finish(),
            };
            let to = To::State(child, key);
            if first {
                ways[i].word = word;
                ways[i].to = to;
                first = false;
            } else {
                ways.push(Way { to, word, pass });
            }
        }
        drop(ways);
        // (Saturating: `let_go` may have let go of `spot`.)
        hunter.states = (hunter.states + spot.states()).saturating_sub(held);
        true
    }
}
