//! An exact solver for "win this turn" lethal puzzles, by the
//! rules a client that offers them plays by ("the client" below).
//!
//! A puzzle is a saved `GameState` in which player 0 must make player 1
//! lose by the end of player 0's end step. The opponent never gets priority
//! (`ApplyFlags::auto_pass`) and only declares blockers, by a fixed policy.
//! So solving one is single-agent, deterministic planning: the solver
//! searches every line the player can play from the start, by the client's
//! replay rule, and reports every winning line up to equivalence (or that
//! there is none), whether the stored solutions are among them, and which
//! cards appear in no win.
//!
//! # Use
//!
//! ```text
//! cargo run --release -p mtg-engine-solver --features jemalloc --example solve -- <puzzle.json>... [--secs 60] [--threads 8] [--table-mb 1024]
//! ```
//!
//! prints, per puzzle, whether it has a win, whether the search was
//! **exhaustive** (a proof), the distinct winning lines (each as one
//! representative), whether each stored solution was found, and the hand
//! cards in no winning line. `--check-moves` checks that each step of the
//! stored solutions is among the moves generated; `--replay` only replays
//! them. The library: [`Puzzle::from_json`], then
//! `Search::new(start, Options).run()` → [`Report`] (serializable). For a
//! build without threads or a clock (wasm), `Options::inline` runs one
//! worker on the calling thread, with a node budget (`max_nodes`) and
//! `time_limit: Duration::MAX`.
//!
//! To go through every position by another measure than winning (the most
//! damage, say), take the moves from [`Search::successors`] and the keys
//! from [`Search::follow`]: they tell positions apart as the search does.
//! [`canon::key`] tells apart many that have the same future.
//!
//! # Modules
//!
//! - [`play`]: the client's play loop: `act` (apply with the opponent auto-passing, then
//!   `settle`), the deadline hold, the outcome, trigger reordering, replay.
//! - [`blocking`]: the opponent's blocking policy, with its priorities
//!   and tie-break order.
//! - [`moves`]: every legal action of the player in a state, from the
//!   engine's queries, each checked with `apply`; [`targets`], [`costs`] and
//!   [`payments`] enumerate the choices an action carries.
//! - [`position`]: the key of a state for the transposition table, the same
//!   for every way of reaching the same position; [`canon`]: the key of a
//!   state exactly, up to renumbering.
//! - [`table`]: the transposition table, in a fixed amount of memory.
//! - [`search`]: the depth-first search with the shared table, workers in
//!   parallel, and the report.
//! - [`describe`]: actions in words, line signatures.
//!
//! # Equivalence and pruning: what is searched, and why it is enough
//!
//! The search never cuts a line short except where the rules make its
//! outcome known, and merges or leaves out a line only when another line
//! searched reaches the same states. Each rule, with its argument:
//!
//! 1. **Transposition table** (`position`, `table`). A position is
//!    searched once while its entry is in the table (an evicted one is
//!    searched again: see "Memory" below), whatever the order of the
//!    actions that led to it. Its key is the whole state (every field, so
//!    new engine fields are covered) but for what's only bookkeeping (the
//!    log, the per-`apply` inputs and outputs, the allocation counters),
//!    the names of objects and timestamps, and what nearly always nothing
//!    asks about: this turn's events, the order of zones that are only
//!    collections, what's known of objects that are gone. What asks about
//!    those isn't judged from the cards but noted by the engine as it
//!    happens (`mtg_engine_core::lookups`): when anything the search does
//!    looks up something its keys leave out, it starts over with keys that
//!    keep it (`Search::run_keep`). So when it ends, all it did depended
//!    only on what its keys keep, and two states with one key have the same
//!    futures. `solve --check-merges 1` plays both states of every merge
//!    forward to check it.
//! 2. **Deadline**: a move that takes the game past the end step is a loss, so the search never goes past it; a finished game
//!    is a leaf.
//! 3. **Cycles**: a line that goes back to a position already on it is cut
//!    there; the line without the loop does the same. What's below stands
//!    or falls with that position, and is settled with it
//!    (`search::Worker::visit`).
//! 4. **Payments up to equivalence** (`payments`): interchangeable mana
//!    sources (equal permanents but for identity, not creatures, nothing
//!    attached, same effects on them) are used first-of-class; only minimal
//!    sets of sources (tapping an extra one is the same as activating it on
//!    its own first, a move of its own); every choice of which pool units
//!    pay when two or more kinds are there to choose from. The order of
//!    interchangeable sources on the battlefield is read only for creatures
//!    (the blocking tie-break), which they are not.
//! 5. **Mana abilities on their own** (`moves::Gen::floats`): an activation
//!    that triggers, costs more than tapping, or changes anything but its
//!    source's tapped status and the pool is always a move. A *pure* one
//!    commutes with every action that neither touches its source nor reads
//!    the pool, and its mana is otherwise only spent by a payment that can
//!    tap the source itself (rule 4), so it is a move only where it can
//!    matter: before the top of the stack resolves when floating and
//!    resolving don't commute (tried: both orders compared), when a move's
//!    costs name the source, and everywhere when some card in the game asks
//!    for a *tapped* permanent (`Context::full_floats`, from the cards'
//!    definitions). Assumed: a permanent tapped for mana that's never spent
//!    is no better than untapped otherwise.
//! 6. **Simultaneous choices in one order**: a declaration of attackers,
//!    a set of objects chosen, a set of targets for one slot and the mana
//!    sources of a payment are generated in one order (the candidates'),
//!    as the rules make them simultaneous; the engine records their events
//!    in list order, which no rule reads.
//! 7. **Trigger and replacement orders**: every order of the player's
//!    triggered abilities put on the stack together (603.3b; at most 5040,
//!    else a gap) and of replacement effects where the engine lists the
//!    choice (616.1e) is a separate child.
//! 8. **X** runs from 0 up to the mana the player can make (each source
//!    measured), and on while some payment is found (a larger X only costs
//!    more).
//! 9. **Duplicates**: children with the same key are searched once.
//! 10. **Creature types up to renaming** (`moves::up_to_equivalence`):
//!     "choose a creature type" (as a permanent enters, or as an effect
//!     resolves) is answered with every type named anywhere in the game
//!     (the state, every object's definitions, the card table: what the
//!     game's cards can bring in), every type the engine's own rules name
//!     (the tokens of amass, embalm, ...; the party), and one type named
//!     nowhere. Creature types are only compared for equality, with names
//!     read from those places (a type chosen earlier is in the state), so
//!     two types named nowhere are interchangeable: renaming one into the
//!     other maps every line from either choice onto a line from the
//!     other. (Assumed: no definition the rules fetch later from the
//!     registry, outside the card table, names it.)
//!
//! 11. **Mana spent up to its types** (`canon::Canon`): when no card the
//!     game can bring in reads the types or sources of the mana spent on
//!     something (converge, adamant, sunburst, "if mana from a Treasure was
//!     spent", ...: `moves::reads_mana_spent`), the records of it are keyed
//!     by their length only (what made it not at all), so paying a generic
//!     cost with each color a source can make is one state. The engine reads those records only
//!     through the quantities and effects cards name, and their length;
//!     a card fetched during the search outside the start's card table that
//!     reads them is a gap.
//!
//! 12. **Steps like the one before** (`search::Worker::visit`): the end
//!     step and the beginning of combat are passed over when all that can be
//!     done in them could have been done in the main phase before, in which
//!     no line wins, and so is the end of combat after the combat damage
//!     step. They must begin just as that step was left (nothing triggers,
//!     ends or is lost), the beginning and the end of combat from every
//!     state the step before goes through, and nothing the search did may
//!     have gone otherwise in them: the engine notes that too
//!     (`Lookups::not_as_in`), and once a step passed over is told from the
//!     one before, the search starts over. `solve --all-steps` searches
//!     every step in full, to compare.
//!
//! Everything the generator can't enumerate exactly is recorded as a gap
//! (`gaps::Gaps`: a card name to choose, multikicker past 4, a decision of
//! the opponent's other than blocks, over 5040 trigger orders, ...), and a
//! search with any gap, or cut by the time or node limit, is not a proof.
//! Two gaps are deliberate. An ability that costs nothing to activate (no
//! mana, no other cost: Dark Maze's "{0}: ...") can be activated again and
//! again, each time adding an effect (or, in response to itself, another of
//! it on the stack), so its positions never repeat and the search would
//! never end; past 3 activations of one ability on a line such activations
//! are left out (`Move::free`, `search::FREE_REPEATS`). And a
//! line is searched to at most 200 steps (`Options::max_depth`, five times
//! the longest stored solution): a loop the player can keep choosing to go
//! round, each turn of it changing the state (Phyrexian
//! Vindicator's prevented damage redirected to itself by Gideon's
//! Sacrifice, targeting you, again and again, counted by something that
//! looks), never repeats a position, so the cycle check never cuts it.
//! # Memory
//!
//! A search runs in bounded memory, whatever its time limit:
//!
//! - The transposition table (`table`) holds at most `Options::table_bytes`
//!   (`solve --table-mb`, default 1024 MB, and never more than a quarter of
//!   the memory available): fixed-size shards, each evicting, once full,
//!   the five eighths of its entries least worth keeping (not wins before
//!   wins, then the fewest states searched below them; never the start).
//!   Sound: an entry is a memo of what the search found below a state, and
//!   a state without one is searched again, finding the same (the engine
//!   is deterministic, the key is the whole state up to renumbering), so an
//!   eviction costs time, never a wrong answer; a proof is still every line
//!   searched. What it can cost is report detail: an evicted win's lines
//!   (`Report::evicted_wins`, then `signatures_truncated`). An entry is
//!   49 bytes, so 1024 MB holds about 14 million states; lost leaves aren't
//!   kept at all (judging one costs nothing).
//! - Along its line a worker keeps each state's unsearched moves with the
//!   states the generator applied them to (to check them): at most 2000
//!   such states per worker (`search::HELD_STATES`), past which a state's
//!   moves are applied again when searched; and lines are at most
//!   `max_depth` long.
//! - The moves found after each line searched are kept for when the search
//!   starts over (it goes down the same lines first): at most 200,000
//!   (`search::PLAYED_MOVES`).
//! - All hunters together keep states they met in about as much memory again
//!   as the table's budget, letting go of those not met for the longest
//!   (`hunt::Hunter::let_go`); the report's signature memo takes at most a
//!   quarter of the table's budget (past it, `signatures_truncated`).
//!
//! # Order, and the hunting workers
//!
//! The order the moves of a state are searched in never changes what an
//! exhaustive search finds, only how soon a win turns up: with the stack
//! empty, passing comes last (a line does what it can in a step before
//! leaving it); with spells or abilities on the stack, passing (letting
//! the top resolve) comes first; declarations of attackers with the most
//! attackers first (`search::order_moves`).
//!
//! That finds what's near the first lines, and a depth-first search can
//! spend its whole time limit inside the first move's subtree. So workers
//! also *hunt* (`Options::hunters`, `search::hunt`): a hunter plays game
//! after game from the start, learns from the best ones which moves to try,
//! and changes a move or two of the best one, again and again. In a search
//! for the first win (`Options::first_win`) every worker takes turns, half
//! of the time hunting and half searching exhaustively. In a search for
//! every win, every third worker from the second on hunts first, until a win
//! is found or for a while (a quarter of the time limit, a minute at most),
//! and then searches exhaustively like the others.
//!
//! Hunters settle nothing in the shared table but the won leaves they
//! reach, so they never make a search exhaustive, nor stop one being so;
//! their wins are real (each line is played by the replay rule) and are
//! reported with the others. A hunter leaves out some moves that seldom
//! matter (`hunt::Learned::floats`) and takes a step to offer nothing new
//! sooner than the search does.
//!
//! The others share the exhaustive search through the table: each goes down
//! the same tree in its own order, and leaves a state that another is
//! searching from until last, when it's likely settled (`Worker::visit`).
//!
//! # Checking the port
//!
//! `solve --replay` plays a file's stored solutions through [`play`] and
//! [`blocking`]: each must win. `solve --check-moves` looks for each of
//! their steps among the generated moves: the only ones to differ are
//! those the rules above leave out (the order inside one action, rule 6;
//! an interchangeable land, rule 4; past the trigger orders cap, rule 7).
//!
//! # What the moves are
//!
//! Casts of every card in the player's hand, the graveyards, exile, the
//! command zone and the top of each library, in every way `cast_info`
//! describes (faces, adventure, halves, fuse, prototype, cleave, overload,
//! bestow, disturb, every alternative cost, kicker and other optional
//! costs, modes, X, targets, additional costs, payments); activations
//! `can_activate` allows, with every mode, X, target and cost; land plays;
//! plot, foretell, suspend, turning face up, unlocking, special actions;
//! mana abilities on their own (rule 5); and every answer to each decision
//! (attacks: every subset of attackers and what each attacks, exert,
//! enlist, bands; damage assignment: every division; objects, targets, options,
//! piles, orders, ...). Each is checked with `apply`.

#[cfg(feature = "jemalloc")]
#[global_allocator]
static ALLOCATOR: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;

pub mod blocking;
pub mod canon;
pub mod costs;
pub mod describe;
pub mod first_targets;
pub mod gaps;
pub mod moves;
pub mod offered;
pub mod options;
pub mod payments;
pub mod play;
pub mod position;
pub mod prof;
pub mod puzzle;
pub mod search;
pub mod table;
pub mod targets;

pub use play::{After, LineStep, Outcome, Refused};
pub use puzzle::{Puzzle, WinKind};
pub use search::{Options, Report, Search};
