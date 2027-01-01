//! A second engine made for self-play: the same card definitions as
//! `mtg-engine-core`, compiled into small tables (`cards`, `compile`), and a
//! game state of thirty kilobytes that is changed in place and copied with a
//! `memcpy` (`state`). `play` has the choices, the stack and the turn; `look`
//! what objects are and what filters and amounts say; `cast`, `mana`,
//! `effects`, `events` and `combat` the rest of the rules.
//!
//! It plays only the cards `cards::Table::add` accepts; it refuses any whose
//! definition says something it can't do exactly. `examples/random_games.rs`
//! plays the same games on both engines and compares every choice.
//!
//! Choices are small steps, one at a time: a card, then each of its targets;
//! each creature that could attack; each that could block.
//!
//! Narrower than the rules, on purpose:
//! - The engine picks the mana sources, creatures that convoke among them,
//!   and mana abilities are only used to pay for something.
//!   `State::careful` has it leave those that can still cast the most. Where
//!   something asks which colours were spent, it spends as many as it can.
//!   Those that do more than make mana may be used at any time besides.
//! - A player's abilities that trigger at once go on the stack in the
//!   engine's order.
//! - A creature blocked by several assigns each either lethal damage or none,
//!   and what is left over to the last one without, else to what it attacks
//!   with trample, else to the last one (510.1c allows any division).
//! - A block a creature with menace doesn't allow is withdrawn when the
//!   blocks are complete.
//! - "Any number of targets" is up to eight.
//! - A creature type is chosen among those of the player's own cards, and a
//!   card's name among the opponent's: a land's among those of theirs that
//!   have been seen, or else the player's own.
//! - Cards that go on the bottom of a library in any order stay in the order
//!   they lie in.
//! - A card with miracle or paradigm is always revealed, or exiled, for it.
//! - Of a permanent with counters of several kinds, what may take any takes
//!   stun counters first, then +1/+1 counters.
//! - Who proliferates always gives an opponent with poison counters another,
//!   and never themselves.
//! - Nobody has cards outside the game.
//! - Of the effects that make damage or counters more, or twice as many, the
//!   oldest goes first, as in the main engine. `State::ordered` says where a
//!   player could have chosen something else (616.1e).
//! - Of a card's own flashback cost and its mana cost, when an effect lets
//!   it be cast for that too, the engine takes the lower.
//! - "Until the end of your next turn" counts on no turn being skipped
//!   before then.
//! - Of a card with several types that may be played once for each, the engine
//!   picks which.
//!
//! What has more objects, or longer lists, than there's room for sets
//! `State::full`: from there on it isn't the game any more.
pub mod both;
pub mod cards;
mod cast;
mod combat;
mod compile;
mod effects;
mod events;
pub mod follow;
mod look;
pub mod mana;
pub mod play;
pub mod state;
