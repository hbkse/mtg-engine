//! # mtg-engine-core
//!
//! A rules engine for Magic: The Gathering built from the Comprehensive Rules:
//! everything but the card definitions, which are the `mtg-engine-cards`
//! crate. Use both through the `mtg_engine` facade.
//!
//! The whole public interface is one function:
//!
//! ```text
//! apply(&game_state, game_action, &flags) -> Result<GameState, InvalidAction>
//! ```
//!
//! A [`GameState`] is an immutable value describing everything about a game.
//! A [`GameAction`] is something a player does: pass priority, play a land,
//! cast a spell, declare attackers, answer a decision the engine asked for.
//! [`apply`] either produces the next state or explains why the action is
//! illegal, leaving the input untouched. [`ApplyFlags`] asks for client
//! conveniences after the action, such as passing priority automatically for
//! some players; `&ApplyFlags::NONE` asks for none.
//!
//! When the engine needs a player to decide something before the game can go
//! on (declare attackers, discard down to hand size, ...), the state carries a
//! [`Decision`] in `state.pending`, and only the matching action from that
//! player is accepted. [`GameState::expected_actor`] tells a client whose
//! move it is.
//!
//! Card behaviour is data, not code: a [`CardDefinition`] lists abilities
//! whose effects are [`Effect`] trees interpreted by the engine. A game
//! carries the definitions it can use, its card table ([`card_table`]),
//! built when it's set up from the card registry, [`registry`] (the
//! compiled cards of `mtg-engine-cards` and cards registered at runtime) or
//! any other [`DefinitionSource`]; during play the engine reads only the
//! table.

// `InvalidAction` carries the pending `Decision`, which is large by design.
#![allow(clippy::result_large_err)]

pub mod ability;
pub mod action;
pub mod card;
pub mod card_table;
pub mod departed;
pub mod effect;
pub mod engine;
pub mod error;
pub mod event;
pub mod i18n;
pub mod ids;
mod layers;
pub mod lookups;
pub mod mana;
pub mod mechanics;
mod name;
pub mod object;
pub mod player;
pub mod queries;
mod reads;
pub mod registry;
pub mod rng;
pub mod saved_cards;
pub mod scenario;
pub mod shared;
pub mod stack;
pub mod state;
pub mod subtypes;
pub mod target;
pub mod this_turn;
pub mod turn;
pub mod visibility;
mod walk;
pub mod zone;

pub use ability::{
    Ability, ActivatedAbility, ActivatedKeyword, Activator, CopyCountersIf, CopyExceptions, Cost,
    DamageRecipient, EnterChoiceKind, Evasion, Instead, Keyword, KeywordAbility, PreventionAmount,
    ProposedEvent, Restriction, SpellMode, StaticAbility, TapCost, Trigger, Who,
};
pub use action::{
    ActivateAbilityBuilder, AdditionalCost, AlternativeCost, ApplyFlags, AttackDeclaration,
    BlockDeclaration, CardToPlay, CastSpellBuilder, DamageAssignment, DeclareAttackersBuilder,
    DeclareBlockersBuilder, EnlistDeclaration, GameAction, ManaSource, Payment, ReplacementOrder,
};
pub use card::{
    CardDefinition, CardType, DoubleFaced, DoubleFacedKind, FlipCard, OracleId, Printing,
    SplitCard, SplitHalf, Supertype,
};
pub use card_table::{CardTable, DefinitionSource, apply_with_cards};
pub use effect::{
    Aggregate, Amount, CantPhaseIn, CharacteristicChanges, Condition, DamageShield, DamageTo,
    DoorChange, Effect, ForAsLongAs, LibraryPosition, ManaProduce, ManaSpent, Objects, PlayTerms,
    PlayUntil, PlayerRef, Quantity, ResolutionCost, ShieldAction,
};
pub use engine::apply;
pub use error::InvalidAction;
pub use event::{
    Bending, EventFilter, EventKind, EventPredicate, GameEvent, History, LastKnown, RandomChoice,
    Window,
};
pub use ids::{ObjectId, PlayerId};
pub use mana::{Color, ManaCost, ManaPool, ManaType, SpecialActionKind};
pub use mechanics::day_night::DayNight;
pub use name::{Name, misused_names};
pub use object::{AbilityIdentity, AttackTarget, CounterKind, Direction, GameObject};
pub use player::{Player, PlayerStatus};
pub use scenario::Scenario;
pub use state::{
    ContinuousEffectKind, Decision, DecisionDescription, EffectChoice, FoundCard, GameConfig,
    GameState, GameStatus, ObjectNote, Outcome, PausedResolution, PlayerConfig, ReplacementChoice,
    ReplacementEffectRef, ResolutionContext, SetupError,
};
pub use target::{
    ControllerFilter, EventRole, FilterZone, LastObjects, ObjectFilter, Predicate, SharedQuality,
    SourceRelation, Target, TargetFilter, TargetSpec, Together,
};
pub use turn::Step;
pub use zone::Zone;
