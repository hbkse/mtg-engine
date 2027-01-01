//! The complete state of a game. `GameState` is a plain value: clone it,
//! serialize it, diff it. It is only ever changed by [`crate::apply`].
//!
//! Rules embodied here (see the engine modules for the process rules):
//! - 100.1 / 100.2: a game of two or more players, each with a deck; 102.2:
//!   in a two-player game the opponent is the other player (`opponents`);
//!   101.4: APNAP order (`apnap_order`).
//! - 103.1: the starting player is chosen at random; 103.3: decks are
//!   shuffled and become libraries (`GameState::new`).
//! - 109.3 / 110.3 / 613.1: current characteristics start from the printed
//!   card and apply counters and continuous effects (`power`, `toughness`,
//!   `has_keyword`); 302.4 / 302.4c: power and toughness are computed from the
//!   printed values plus modifications (every layer: `layers`); 611.3 / 611.3a-b: effects from static abilities apply to whatever
//!   matches at any given moment, only while the source is on the battlefield;
//!   611.2c: effects from resolved spells are locked to the objects they
//!   affected (`ContinuousEffect::affected`); 613.7 / 613.7b: continuous effects
//!   carry timestamps.
//! - 208.5: a creature with no printed power has none here (`None`), which
//!   callers treat as 0.
//! - 109.4b: a trigger waiting to go on the stack already has a controller
//!   (`PendingTrigger::controller`).
//! - 400.7: moving zones makes a new object, so ids are reassigned
//!   (`new_object`).

mod abilities;
mod characteristics;
mod combat;
mod continuous;
mod decisions;
mod limits;
mod mana;
mod names;
mod objects;
mod on_the_stack;
mod permissions;
mod resolving;
mod setup;
mod statics;
mod triggers;

use crate::ability::{Ability, ProposedEvent, StaticAbility};
use crate::card::{CardDefinition, OracleId};
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::object::GameObject;
use crate::player::Player;
use crate::rng::Rng;
use crate::stack::StackEntry;
use crate::target::Target;
use crate::turn::{Step, TurnState};
use crate::zone::Zone;
pub use abilities::{AbilitiesAsCast, AbilityList};
pub(crate) use continuous::or_chosen_color;
pub use continuous::{
    ContinuousEffect, ContinuousEffectKind, CreatedBy, Duration, EffectOrigin, PreventedAtOnce,
    PreventionShield, RegenerationThen, ReplacementChoice, ReplacementEffectRef, ShieldDivision,
    StaticPrevented, StaticPreventionChoice,
};
pub use decisions::{
    ActionUnderWay, Arrival, ArrivalPlace, Asking, Decision, DecisionDescription, EffectChoice,
    FoundCard, ObjectNote, UntapLimit, Wanted,
};
use permissions::taps_or_filter;
pub use permissions::{PlayPermission, SpecialActionGrant, StaticPlay, TapsForMana};
pub use resolving::{
    AllowedCost, ChosenFor, LARGEST_NUMBER, Outcome, PaidFor, PausedResolution, PlayingBy,
    ResolutionContext, Resolving, Roles, SecretNumber, SimultaneousAction, SimultaneousBatch,
};
use serde::{Deserialize, Serialize};
pub use setup::{GameConfig, MulliganState, PlayerConfig, SetupError};
pub(crate) use statics::ActiveStatics;
use std::collections::BTreeMap;
pub use triggers::{
    DelayedAt, DelayedTrigger, HeldAbility, HeldTrigger, PendingTrigger, TriggersWhen,
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub enum GameStatus {
    /// Rule 103.5: players are deciding on their opening hands.
    Mulligans,
    InProgress,
    /// Rule 104: `winner` is `None` for a draw.
    Finished {
        winner: Option<PlayerId>,
    },
}

/// `true`, as a serde default.
fn yes() -> bool {
    true
}

/// Whether a flag that defaults to `true` is `true` (left out when saved).
fn is_yes(b: &bool) -> bool {
    *b
}

fn is_zero_u32(n: &u32) -> bool {
    *n == 0
}

/// `PlayPermission::group_plays`'s serde default.
fn one_play() -> u32 {
    1
}

fn is_one_play(n: &u32) -> bool {
    *n == 1
}

/// Rule 610.3: cards an effect exiled until the next event `until` matches,
/// as the effect's source and controller see it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ExiledUntil {
    pub cards: Vec<ObjectId>,
    pub until: crate::event::EventFilter,
    pub source: ObjectId,
    pub controller: PlayerId,
}

/// Rule 508.4: an instruction putting permanents onto the battlefield
/// attacking ("put it onto the battlefield tapped and attacking", "create a
/// tapped and attacking token"): the creatures it puts there enter
/// attacking, so "whenever a creature enters attacking" sees them (603.6a).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct EnteringAttacking {
    /// What they attack when the effect says ("attacking that player", the
    /// same as the returned creature); `None`: each one's controller
    /// chooses as it enters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<crate::object::AttackTarget>,
    /// "Attacking [this player] or a planeswalker they control": each one's
    /// controller chooses among those only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub of: Option<PlayerId>,
    /// The creatures that entered attacking while their controller had more
    /// than one thing to choose from: they entered attacking the first, and
    /// the choice is asked right after the instruction
    /// (`EffectChoice::AttackTarget`), before anything is put on the stack.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub to_choose: Vec<ObjectId>,
}

/// A permanent that entered the battlefield but is waiting for an "as this
/// enters, choose ..." decision (rule 614.12a) before its entry completes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct EnteringChoice {
    pub object: ObjectId,
    /// The opponent whose hand is looked at, once chosen.
    pub looked_at: Option<PlayerId>,
    /// "You may pay N life; if you don't, it enters tapped": whether life
    /// was paid, once decided.
    #[serde(default)]
    pub life_paid: Option<bool>,
    /// "You may have this enter as a copy": whether that was decided.
    #[serde(default)]
    pub copy_decided: bool,
    /// Rule 303.4f: an Aura entering other than by resolving as an Aura
    /// spell still has to have what it enchants chosen.
    #[serde(default)]
    pub choose_enchanted: bool,
    /// Rule 614.13: whether its "as this enters, exile ..." was done.
    #[serde(default)]
    pub exile_decided: bool,
    /// Rule 614.12a: whether its "as this enters, choose a [object]" was
    /// made.
    #[serde(default)]
    pub object_chosen: bool,
    /// Rule 701.4a: "you may behold a [quality]; if you don't, it enters
    /// tapped": whether it was beheld, once decided.
    #[serde(default)]
    pub beheld: Option<bool>,
    /// "You may have this enter tapped": whether that was decided.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub tapped_decided: bool,
    /// Rule 702.82a: how many permanents its devour abilities sacrificed,
    /// once decided.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub devoured: Option<u32>,
    /// Rule 702.82a: the permanents chosen for its devour ability, held
    /// until every devour choice of the permanents entering with it is
    /// made: all creatures devoured this way are sacrificed at the same
    /// time (rulings; `mechanics::devour`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub devouring: Vec<ObjectId>,
    /// Rules 702.38a-b: how many cards were revealed for each amplify
    /// instance so far.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub amplified: Vec<u32>,
    /// Rule 614.1a: it has no `StaticAbility::EntersOnlyIf`, or what that
    /// asks for was done.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub may_enter: bool,
    /// The event of it leaving the zone it was in for the battlefield, while
    /// it might still not enter (`mechanics::enters_only_if`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held_event: Option<Box<crate::event::GameEvent>>,
    /// Rules 400.7 / 404.2: while it might still not enter, the cards of the
    /// zone it was in, in that zone's order, as it was before the cards
    /// entering with it left: it stays in its place among them.
    #[serde(
        default,
        alias = "graveyard_was",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub zone_was: Vec<ObjectId>,
    /// Rules 702.136a-b: each riot instance's answer so far (`true`: the
    /// additional +1/+1 counter; `false`: haste).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub riots: Vec<bool>,
    /// Rule 702.104a: each tribute instance's answer so far, by the
    /// opponent asked: `Some(player)` paid it (that player puts the
    /// counters), `None` didn't; with the number of counters.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tributes: Vec<(Option<PlayerId>, u32)>,
    /// Rule 702.98a: each unleash instance's answer so far (`true`: the
    /// additional +1/+1 counter).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unleashes: Vec<bool>,
    /// Rules 614.1c / 614.12: the kinds of counter chosen so far for its
    /// `StaticAbility::EntersWithCounterChoice` (one of each).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub chosen_counters: Vec<crate::object::CounterKind>,
    /// Rule 614.12a: "as this enters" choices that couldn't be made (no
    /// card of the kind was revealed), so nothing was chosen.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub no_choice: Vec<crate::ability::EnterChoiceKind>,
    /// Rules 303.4f / 614.12a: the permanents that entered the battlefield
    /// at the same time as it. Its "as this enters" choices are made as it
    /// enters, before those are on the battlefield, so they aren't among
    /// them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub entered_with: Vec<ObjectId>,
    /// Rule 508.4: what it attacks, once chosen, when it enters attacking
    /// with more than one thing to attack (`EnterChoiceKind::AttackTarget`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attack_target: Option<crate::object::AttackTarget>,
    /// Rule 708.11: not entering but being turned face up by this player:
    /// only its "as this enters or is turned face up" choices
    /// (`StaticAbility::AlsoAsTurnedFaceUp`) are made, and then its turning
    /// face up finishes (its "as turned face up" effects, then
    /// `GameEvent::TurnedFaceUp`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub turning_face_up: Option<PlayerId>,
    /// Rule 708.11: its `AlsoAsTurnedFaceUp(AsEntersBecomes)` choice was
    /// made in this pass (the ability stays, to apply again the next time
    /// it's turned face up).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub becomes_chosen: bool,
    /// Rules 614.1c / 707.9e: the copy effect it enters with has it enter
    /// tapped. A later copy effect's takes its place.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub copy_enters_tapped: bool,
    /// Rules 122.6a / 707.9e: the additional counters that copy effect has
    /// it enter with. A later copy effect's take their place.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub copy_enters_with: Vec<(crate::object::CounterKind, u32)>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
// The derived (de)serialization is `GameState::serialize` /
// `GameState::deserialize`; loading completes the card table after it
// (see the `Deserialize` impl below).
#[serde(remote = "Self")]
pub struct GameState {
    pub status: GameStatus,
    /// Rule 103.4: the starting life total (for "greater than your starting
    /// life total").
    pub starting_life: i32,
    /// Indexed by `PlayerId`.
    #[serde(deserialize_with = "crate::player::load_players")]
    pub players: Vec<Player>,
    pub objects: crate::shared::Shared<BTreeMap<ObjectId, crate::shared::Shared<GameObject>>>,
    pub battlefield: Vec<ObjectId>,
    pub exile: Vec<ObjectId>,
    /// Bottom of the stack first; the last entry resolves next.
    pub stack: Vec<StackEntry>,
    /// Rule 732.1: the game's day/night designation; `None` (neither) as
    /// the game starts (`mechanics::day_night`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub day_night: Option<crate::mechanics::day_night::DayNight>,
    /// Rules 726.1 / 726.3: the monarch; `None` until an effect has a player
    /// become it (`mechanics::monarch`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub monarch: Option<PlayerId>,
    /// Rules 727.1 / 727.3: the player who has the initiative; `None` until
    /// an effect has a player take it (`mechanics::initiative`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub initiative: Option<PlayerId>,
    pub turn: TurnState,
    /// The player who currently has priority (rule 117). `None` while a
    /// decision is pending or the game hasn't started.
    pub priority: Option<PlayerId>,
    /// Rule 117.4: how many players have passed in succession.
    pub consecutive_passes: usize,
    pub pending: Option<Decision>,
    /// Rule 608.2d: the spell or ability whose resolution is waiting on
    /// `pending` (an `EffectChoice`).
    pub paused_resolution: Option<PausedResolution>,
    pub pending_triggers: Vec<PendingTrigger>,
    /// Triggered abilities waiting for the end of their group of
    /// simultaneous events to know whether they trigger (`HeldTrigger`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub held_triggers: Vec<HeldTrigger>,
    pub continuous_effects: crate::shared::Shared<Vec<ContinuousEffect>>,
    /// Delayed triggered abilities waiting for their moment (rule 603.7).
    pub delayed_triggers: Vec<DelayedTrigger>,
    /// Rule 116.2c: actions effects let a player take later ("until end of
    /// turn, you may pay {1} any time you could cast an instant"), until
    /// end of turn.
    #[serde(default)]
    pub special_actions: Vec<SpecialActionGrant>,
    /// Permissions to play cards from exile or graveyards ("you may play
    /// that card this turn").
    pub play_permissions: Vec<PlayPermission>,
    /// The objects in the command zone (rule 408): emblems (114) and the
    /// others whose abilities function there, and cards put there (a
    /// commander, `GameState::card_in_command_zone`), whose abilities do only
    /// if they say so (113.6b).
    pub command: Vec<ObjectId>,
    /// Permanents whose "as this enters" choice hasn't been made yet
    /// (rule 614.12a); their entry completes once it is.
    pub entering: Vec<EnteringChoice>,
    /// Rule 611.2e: characteristic changes that apply to these objects as
    /// they enter the battlefield (keyed by their id before they move).
    #[serde(default)]
    pub entering_with: Vec<(ObjectId, crate::effect::CharacteristicChanges)>,
    /// Last known information (rules 113.7a, 608.2h): objects that left the
    /// battlefield this turn, keyed by the id they got in their new zone
    /// (and their old one), spells that left the stack this turn, keyed
    /// by their id on the stack, and cards that left a graveyard, exile, the
    /// command zone or a hand this turn, keyed by their id there.
    pub last_known: crate::departed::Departed,
    /// Rules 608.2h / 707.10: the stack entries (targets, modes, X and
    /// other choices) of spells that left the stack this turn other than
    /// by resolving, and of abilities countered this turn (or resolved while
    /// something on the stack targeted them), by their id
    /// there, so "copy that spell" / "copy that ability" still copies one
    /// countered in response; a resolving instant's or sorcery's entry until
    /// it has resolved, and after that as long as its epic ability copies it
    /// (702.50a). A mana ability with {X} in its activation cost too, which
    /// never was on the stack (605.3b) but may be copied onto it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub left_stack: Vec<crate::stack::StackEntry>,
    /// Rules 608.2g / 608.2n: the ability that's resolving, which stays on
    /// the stack until it has, so a spell cast while its instructions are
    /// followed can target it. Kept apart from `stack`, where whatever is
    /// put there meanwhile goes above it, as nothing else changes it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolving_ability: Option<Box<crate::stack::StackEntry>>,
    /// Rules 608.2h / 400.7: cards that left a graveyard, exile, the
    /// command zone or a hand this turn after leaving the battlefield earlier this
    /// turn, keyed by their id in that zone: how they last existed there.
    /// (`last_known` keeps, under the same id, how the permanent they were
    /// last existed, which that permanent's "this" abilities look back at,
    /// 603.10a.)
    #[serde(default, skip_serializing_if = "crate::departed::Departed::is_empty")]
    pub last_known_off_battlefield: crate::departed::Departed,
    /// Rule 700.1: the events of this turn and the previous one, which
    /// "this turn" / "last turn" texts look back at (rule 603.10).
    #[serde(default)]
    pub history: crate::event::History,
    /// Rules 610.3 / 610.3d: cards to return from "until [this] leaves"
    /// exile (or phased-out permanents that phase in, 610.4), gathered while the event that ended the durations finishes,
    /// then returned together (see `zones::return_until_exiled`).
    #[serde(default)]
    pub until_returns: Vec<ObjectId>,
    /// Rule 610.3: cards in exile until an event happens
    /// (`Effect::ExileUntilEvent`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exiled_until: Vec<ExiledUntil>,
    /// Rule 611.2f: effects waiting for the next matching spell a player
    /// casts this turn: (player, spell filter, ability it gains).
    #[serde(default)]
    pub next_spell_effects: Vec<(PlayerId, crate::target::ObjectFilter, Ability)>,
    /// While `Some`, permanents entering the battlefield hold back their
    /// "enters" triggers, so that several entering at once see each other
    /// (rule 603.6a: they entered simultaneously).
    #[serde(default)]
    pub simultaneous_entries: Option<Vec<ObjectId>>,
    /// While `Some`, the instruction being followed puts permanents onto
    /// the battlefield attacking (rule 508.4): each creature entering
    /// enters attacking, as part of that event.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entering_attacking: Option<EnteringAttacking>,
    /// Rule 701.23a: the player searching their library now, as the
    /// instruction being followed has them do: from when they look at it to
    /// when they've found what they want
    /// (`StaticAbility::ControlledWhileSearching` asks).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub searching: Option<PlayerId>,
    pub mulligan: MulliganState,
    pub next_object_id: u32,
    pub next_timestamp: u64,
    pub rng: Rng,
    /// Rule 616.1e: the orders of replacement effects the engine chose for
    /// players during the `apply` call that returned this state, where the
    /// order mattered (see `ReplacementChoice` for the client contract).
    /// Emptied by every `apply` call.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub replacement_choices: Vec<ReplacementChoice>,
    /// The `GameAction::WithReplacementOrder` overrides of the `apply` call
    /// in progress; always empty outside one.
    #[serde(skip)]
    #[schemars(skip)]
    #[doc(hidden)]
    pub replacement_order: Vec<crate::action::ReplacementOrder>,
    /// The controller of the spell or ability whose instructions are being
    /// followed (rule 608.2), for what caused an event (rule 603.2: "a
    /// spell or ability an opponent controls causes ..."); `None` outside
    /// a resolution, so always outside an `apply` call.
    #[serde(skip)]
    #[schemars(skip)]
    #[doc(hidden)]
    pub resolving: Option<Resolving>,
    /// Rules 601.2c / 601.2f: the card being cast and the targets chosen
    /// for it, while they're checked and while its total cost is determined
    /// ("spells you cast that target a creature cost {2} less"); the object
    /// has the X announced (202.3e). `None` otherwise, so always outside an
    /// `apply` call or a client's question about casting it.
    #[serde(skip)]
    #[schemars(skip)]
    #[doc(hidden)]
    pub casting_targets: Option<(ObjectId, Vec<Target>)>,
    /// Rules 601.2a / 601.2g-h: the card being cast, while its costs are
    /// paid: it's on the stack by then, so it's in no zone's list and nothing
    /// moves it (`zones::begin_to_pay_for`). Its object keeps the zone it's
    /// cast from until they're paid. `None` otherwise, so always outside an
    /// `apply` call.
    #[serde(skip)]
    #[schemars(skip)]
    #[doc(hidden)]
    pub paid_for: Option<PaidFor>,
    /// Rule 601.3: the permission a card is being played by, when its player
    /// named it (`CastSpell::permission`); `None` otherwise, so always
    /// outside an `apply` call or a client's question about playing it.
    #[serde(skip)]
    #[schemars(skip)]
    #[doc(hidden)]
    pub playing_by: Option<PlayingBy>,
    /// Rule 702.167a: the player activating a craft ability, while they
    /// pay its costs (602.2), for what moves then
    /// (`GameEvent::ZoneChange::crafting`); `None` otherwise, so always
    /// outside an `apply` call.
    #[serde(skip)]
    #[schemars(skip)]
    #[doc(hidden)]
    pub crafting: Option<PlayerId>,
    /// Rule 701.21a: the permanent being sacrificed, while it moves
    /// (`GameEvent::ZoneChange::sacrificed`); `None` otherwise.
    #[serde(skip)]
    #[schemars(skip)]
    #[doc(hidden)]
    pub sacrificing: Option<ObjectId>,
    /// Rule 701.25a: the card being put into the graveyard by surveilling,
    /// while it moves (`GameEvent::ZoneChange::surveilled`); `None`
    /// otherwise.
    #[serde(skip)]
    #[schemars(skip)]
    #[doc(hidden)]
    pub surveilling: Option<ObjectId>,
    /// Rule 615.7: how the shielded player divided a prevention shield
    /// among the sources of damage being dealt at the same time
    /// (`Decision::PreventionShieldChoice`), kept from the answer until that
    /// damage is dealt; empty otherwise.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shield_divisions: Vec<ShieldDivision>,
    /// The action that asks the pending decision, if it happens again with
    /// the answer (`engine::ask`); `None` for a decision the game goes on
    /// from, or with none pending.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub under_way: Option<Box<ActionUnderWay>>,
    /// The spell or ability whose instructions ask the pending decision, if
    /// the action under way happens again with the answer (`paused_resolution`
    /// has the one waiting there otherwise): for display.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asked_by: Option<Box<Resolving>>,
    /// Only while an `apply` call runs.
    #[serde(skip)]
    #[schemars(skip)]
    #[doc(hidden)]
    pub asking: Asking,
    /// Rules 401.4 / 404.3: the cards replacement effects put on top or at
    /// the bottom of a library, and those put into a graveyard when its
    /// order matters, in the current group of simultaneous events, for
    /// their owner to order once it ends (`zones::order_arrivals`).
    /// Always empty outside an `apply` call.
    #[serde(skip)]
    #[schemars(skip)]
    #[doc(hidden)]
    pub arrivals: Vec<Arrival>,
    /// Rules 615.10 / 615.7 / 616.1: what the controllers of static
    /// prevention abilities chose about the damage being dealt at the same
    /// time (`Decision::OptionalPreventionChoice`,
    /// `Decision::PreventionDivisionChoice`), kept from the answer until
    /// that damage is dealt; empty otherwise.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub static_preventions: Vec<StaticPreventionChoice>,
    /// Rule 615.10: how much of each source's damage each static
    /// prevention ability preventing N of a source's damage together
    /// (`PreventionAmount::NPerSource`) has prevented of the damage being
    /// dealt at the same time. Always empty outside the dealing of damage,
    /// so outside an `apply` call.
    #[serde(skip)]
    #[schemars(skip)]
    #[doc(hidden)]
    pub static_prevented: Vec<StaticPrevented>,
    /// Rules 615.5 / 510.2: the static prevention effects with an
    /// additional effect ("if damage would be dealt to [it], prevent that
    /// damage and [effect]") that applied to the damage being dealt at the
    /// same time, with what each applied to; their additional effects
    /// follow once that damage is dealt (`damage::dealt_at_once`). Always
    /// empty outside the dealing of damage, so outside an `apply` call.
    #[serde(skip)]
    #[schemars(skip)]
    #[doc(hidden)]
    pub prevented_at_once: Vec<PreventedAtOnce>,
    /// Rule 603.10a: how the permanents on the battlefield were just
    /// before the first of the current group of simultaneous events
    /// (603.2c) took one of them off the battlefield: leaves-the-battlefield
    /// abilities, and the last known information of each permanent that
    /// leaves in that group, look back to it. Taken as that first one
    /// leaves; a convenience of the running engine, never saved.
    #[serde(skip)]
    #[schemars(skip)]
    #[doc(hidden)]
    pub before_departures: BeforeDepartures,
    /// What the `apply` call that returned this state did, oldest first
    /// (its automatic passes included): one message per entry
    /// (`queries::log_text` has them in words). Emptied by every `apply` call, so a client keeps the game's history itself,
    /// appending each call's entries to what it already shows; a state
    /// built without `apply` (a new game, a `Scenario`) holds what setting
    /// it up did. The rules never read it (the history they read is
    /// `history`). A state saved when the log held the whole game loads
    /// with it, and the next `apply` returns only its own entries; one
    /// saved when entries were plain text reads each as text shown as it
    /// is.
    pub log: crate::shared::Shared<Vec<crate::i18n::Message>>,
    /// The card table (`crate::card_table`): every card and token
    /// definition the game may need, by oracle id — the game's cards and
    /// what they can bring in (tokens, a named card, a meld pair's back
    /// face, the dungeons). The rules read definitions only from here
    /// during play; one they need that isn't here refuses the action
    /// (`InvalidAction::MissingCards`). Saved like the game's cards
    /// (`saved_cards`): each printed card or token by reference to its
    /// oracle id, in either form, since clients read cards from the
    /// objects. A state saved without it, or with cards it lacks, gets it
    /// completed as it loads, from the engine's cards.
    #[serde(default, with = "crate::saved_cards::table")]
    #[schemars(with = "std::collections::BTreeMap<String, crate::saved_cards::SavedCard>")]
    pub card_table: crate::card_table::CardTable,
    /// The definitions the rules needed during the current `apply` call
    /// that the card table doesn't have; that call then refuses
    /// (`InvalidAction::MissingCards`). Always empty between calls.
    #[serde(skip)]
    #[schemars(skip)]
    #[doc(hidden)]
    pub missing_cards: Vec<crate::card::OracleId>,
}

impl Serialize for GameState {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        GameState::serialize(self, s)
    }
}

impl<'de> Deserialize<'de> for GameState {
    /// The state as saved, its card table completed from the engine's
    /// cards (`crate::card_table`): a state saved before games carried
    /// their cards gets its table here, from its cards and what they
    /// reference.
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let mut state = GameState::deserialize(d)?;
        crate::engine::control::update_older_save(&mut state);
        state.complete_card_table(&crate::card_table::Registry);
        Ok(state)
    }
}

/// Rule 603.10a: the battlefield just before the current group of
/// simultaneous events began taking permanents off it
/// (`GameState::before_departures`): each permanent's characteristics,
/// for the group it was taken in (the turn and `History::group`). It is
/// derived from the state, so states compare equal whatever it holds.
#[doc(hidden)]
#[derive(Clone, Debug, Default)]
pub struct BeforeDepartures {
    pub(crate) group: Option<(u32, u32)>,
    pub(crate) characteristics:
        std::sync::Arc<BTreeMap<ObjectId, std::sync::Arc<crate::card::CardDefinition>>>,
    /// Rule 701.15b: the players who had goaded each, for those goaded.
    pub(crate) goaded: BTreeMap<ObjectId, Vec<PlayerId>>,
    /// Rule 506.5: the only one attacking and the only one blocking, if
    /// there was one.
    pub(crate) alone_in_combat: Vec<ObjectId>,
    /// Rule 208.4b: the base power of each creature whose power isn't that.
    pub(crate) base_power: BTreeMap<ObjectId, i32>,
    /// Rule 208.4b: likewise its base toughness.
    pub(crate) base_toughness: BTreeMap<ObjectId, i32>,
    /// Which abilities the triggered ones with a limit ("only once each
    /// turn") and those that look back were, by their index among those
    /// characteristics.
    pub(crate) identities: Vec<(ObjectId, usize, crate::object::AbilityIdentity)>,
}

impl PartialEq for BeforeDepartures {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for BeforeDepartures {}

impl GameState {
    /// The controller of the spell or ability resolving now, if any (rule
    /// 603.2: what caused an event).
    pub(crate) fn resolving_controller(&self) -> Option<PlayerId> {
        self.resolving.as_ref().map(|r| r.controller)
    }

    /// Rule 115.1: the targets chosen for the spell `id` (`spells_only`) or
    /// a spell or ability whose source is `id`: on the stack, or resolving
    /// now (608.1: it has left the stack while it resolves).
    pub(crate) fn chosen_targets_of(&self, id: ObjectId, spells_only: bool) -> Option<&[Target]> {
        let on_stack = self
            .stack
            .iter()
            .find(|e| e.source_object() == id && (!spells_only || e.is_spell()));
        match on_stack {
            Some(e) => Some(&e.targets),
            None => self
                .resolving
                .as_ref()
                .filter(|r| r.source == id && (!spells_only || r.spell))
                .map(|r| r.targets.as_slice())
                // Rules 601.2c / 601.2f: a card being cast, its targets
                // chosen, as its total cost is determined.
                .or_else(|| {
                    self.casting_targets
                        .as_ref()
                        .filter(|(card, _)| *card == id)
                        .map(|(_, targets)| {
                            crate::engine::casting::note_targets_asked();
                            targets.as_slice()
                        })
                }),
        }
    }

    /// A new game ([`GameState::new_with_cards`]), its card table
    /// completed from the card registry.
    pub fn new(config: GameConfig) -> Result<GameState, SetupError> {
        GameState::new_with_cards(config, &crate::card_table::Registry)
    }

    /// A new game from `config`: the decks become libraries (shuffled
    /// unless `shuffle` is off), the sideboards stay outside the game, and
    /// the game's card table holds the players' cards and what they can
    /// bring in, from `source` (`GameState::complete_card_table`).
    pub fn new_with_cards(
        config: GameConfig,
        source: &dyn crate::card_table::DefinitionSource,
    ) -> Result<GameState, SetupError> {
        if config.players.len() < 2 {
            return Err(SetupError::NotEnoughPlayers);
        }
        for (i, p) in config.players.iter().enumerate() {
            if p.deck.is_empty() {
                return Err(SetupError::EmptyDeck(i));
            }
        }
        let n = config.players.len();
        let names: Vec<&str> = config.players.iter().map(|p| p.name.as_str()).collect();
        let mut state = GameState::blank(&names, config.starting_life, config.seed);
        for (i, p) in config.players.iter().enumerate() {
            let pid = PlayerId(i as u8);
            let mut library: Vec<ObjectId> = p
                .deck
                .iter()
                .map(|card| state.new_object(card.clone(), pid, Zone::Library(pid)))
                .collect();
            if config.shuffle {
                state.rng.shuffle(&mut library);
            }
            // Rule 103.2a: the deck it starts with, before the companion.
            state.players[i].starting_deck_size = library.len() as u32;
            state.players[i].library = library;
            // Rules 100.4 / 400.11a: the sideboard is outside the game.
            state.players[i].sideboard = p.sideboard.clone();
            // Rules 103.2b / 702.139a-b: a companion revealed from it, if
            // the starting deck meets its condition.
            if let Some(index) = p.companion {
                let condition = p
                    .sideboard
                    .get(index)
                    .and_then(crate::mechanics::companion::condition)
                    .ok_or(SetupError::NotACompanion(i))?;
                let deck = state.players[i].library.clone();
                if !crate::mechanics::companion::deck_meets(
                    &state,
                    pid,
                    &deck,
                    condition,
                    config.minimum_deck_size,
                ) {
                    return Err(SetupError::CompanionConditionNotMet(i));
                }
                state.players[i].companion = p.sideboard[index].oracle_id.clone();
            }
        }
        let starting = match config.starting_player {
            Some(p) => {
                if p.0 as usize >= n {
                    return Err(SetupError::NoSuchStartingPlayer(p));
                }
                p
            }
            None => PlayerId(state.rng.below(n as u64) as u8),
        };
        state.turn.active_player = starting;
        state.complete_card_table(source);
        state.log(msg!("log-first-turn", player = state.player_arg(starting)));
        crate::engine::mulligan::begin(&mut state, config.mulligans);
        Ok(state)
    }

    /// A game with players but no cards, not started. Used by `new` and by
    /// [`crate::scenario::Scenario`].
    pub(crate) fn blank(names: &[&str], starting_life: i32, seed: u64) -> GameState {
        GameState {
            status: GameStatus::Mulligans,
            starting_life,
            players: names
                .iter()
                .enumerate()
                .map(|(i, name)| Player::new(PlayerId(i as u8), name, starting_life))
                .collect(),
            objects: BTreeMap::new().into(),
            battlefield: vec![],
            exile: vec![],
            stack: vec![],
            day_night: None,
            monarch: None,
            initiative: None,
            turn: TurnState {
                number: 0,
                active_player: PlayerId(0),
                step: Step::Untap,
                blockers_pending: vec![],
                attackers_chosen: None,
                repeat_cleanup: false,
                extra_combat_phases: 0,
                extra_combat_attackers: vec![],
                extra_combat_ids: vec![],
                combat_phase_id: None,
                attackers_this_combat: None,
                extra_turns: vec![],
                extra_turns_after_next: vec![],
                extra_turn: None,
                after_extra_turns: None,
                declare_attackers_began: false,
                upkeep_ended: false,
                after_skip: vec![],
                had_attackers: false,
                blockers_declared: false,
                extra_steps: vec![],
                phases_after: vec![],
                phases_after_main_phase: vec![],
                lone_step_phase: false,
                end_turn_requested: false,
                end_combat_requested: false,
                damage_assignment_pending: vec![],
                damage_assigned: vec![],
                first_strikers: vec![],
            },
            priority: None,
            consecutive_passes: 0,
            pending: None,
            paused_resolution: None,
            pending_triggers: vec![],
            held_triggers: vec![],
            continuous_effects: Default::default(),
            delayed_triggers: vec![],
            special_actions: vec![],
            play_permissions: vec![],
            command: vec![],
            entering: vec![],
            entering_with: vec![],
            last_known: Default::default(),
            left_stack: vec![],
            resolving_ability: None,
            last_known_off_battlefield: Default::default(),
            history: crate::event::History::default(),
            until_returns: vec![],
            exiled_until: vec![],
            next_spell_effects: vec![],
            simultaneous_entries: None,
            entering_attacking: None,
            searching: None,
            mulligan: MulliganState::default(),
            next_object_id: 1,
            next_timestamp: 1,
            rng: Rng::new(seed),
            replacement_choices: vec![],
            replacement_order: vec![],
            resolving: None,
            casting_targets: None,
            paid_for: None,
            playing_by: None,
            crafting: None,
            sacrificing: None,
            surveilling: None,
            shield_divisions: vec![],
            under_way: None,
            asked_by: None,
            asking: Asking::default(),
            arrivals: vec![],
            static_preventions: vec![],
            static_prevented: vec![],
            prevented_at_once: vec![],
            before_departures: BeforeDepartures::default(),
            log: Default::default(),
            card_table: Default::default(),
            missing_cards: vec![],
        }
    }

    // ----- lookups -------------------------------------------------------

    pub fn player(&self, id: PlayerId) -> &Player {
        &self.players[id.0 as usize]
    }

    pub fn player_mut(&mut self, id: PlayerId) -> &mut Player {
        &mut self.players[id.0 as usize]
    }

    pub fn has_player(&self, id: PlayerId) -> bool {
        (id.0 as usize) < self.players.len()
    }

    pub fn object(&self, id: ObjectId) -> Option<&GameObject> {
        self.objects.get(&id).map(|o| &**o)
    }

    pub fn object_mut(&mut self, id: ObjectId) -> Option<&mut GameObject> {
        self.objects.get_mut(&id).map(|o| &mut **o)
    }

    pub fn players_in_game(&self) -> impl Iterator<Item = PlayerId> + '_ {
        self.players.iter().filter(|p| p.in_game()).map(|p| p.id)
    }

    /// The player whose turn came before `player`'s in turn order.
    pub fn player_before(&self, player: PlayerId) -> PlayerId {
        let mut p = player;
        loop {
            let next = self.next_player_in_game(p);
            if next == player {
                return p;
            }
            p = next;
        }
    }

    pub fn opponents(&self, of: PlayerId) -> Vec<PlayerId> {
        self.players_in_game().filter(|p| *p != of).collect()
    }

    /// The next player in turn order who is still in the game (rule 102.1).
    pub fn next_player_in_game(&self, after: PlayerId) -> PlayerId {
        let n = self.players.len();
        let mut i = after.0 as usize;
        for _ in 0..n {
            i = (i + 1) % n;
            if self.players[i].in_game() {
                return PlayerId(i as u8);
            }
        }
        after
    }

    /// Players in APNAP order (rule 101.4).
    pub fn apnap_order(&self) -> Vec<PlayerId> {
        let n = self.players.len();
        let start = self.turn.active_player.0 as usize;
        (0..n)
            .map(|k| PlayerId(((start + k) % n) as u8))
            .filter(|p| self.player(*p).in_game())
            .collect()
    }

    pub fn is_finished(&self) -> bool {
        matches!(self.status, GameStatus::Finished { .. })
    }

    /// The player the engine is waiting on: the one who must answer the
    /// pending decision, or the one who has priority.
    pub fn expected_actor(&self) -> Option<PlayerId> {
        self.pending
            .as_ref()
            .map(Decision::player)
            .or(self.priority)
    }

    pub fn permanents(&self) -> impl Iterator<Item = &GameObject> + '_ {
        self.battlefield.iter().filter_map(|id| self.object(*id))
    }

    pub fn permanents_controlled_by(&self, player: PlayerId) -> Vec<ObjectId> {
        self.permanents()
            .filter(|o| o.controller == player)
            .map(|o| o.id)
            .collect()
    }

    pub fn creatures_controlled_by(&self, player: PlayerId) -> Vec<ObjectId> {
        let _layers = self.layer_session();
        self.permanents()
            .filter(|o| {
                o.controller == player
                    && self
                        .characteristics_arc(o.id)
                        .is_some_and(|c| c.is_creature())
            })
            .map(|o| o.id)
            .collect()
    }

    /// Finds a card in a player's hand by oracle id.
    pub fn find_in_hand(&self, player: PlayerId, card: &OracleId) -> Option<ObjectId> {
        self.player(player)
            .hand
            .iter()
            .copied()
            .find(|id| self.objects[id].card.oracle_id.as_ref() == Some(card))
    }

    /// Finds a permanent controlled by `player` by oracle id.
    pub fn find_on_battlefield(&self, player: PlayerId, card: &OracleId) -> Option<ObjectId> {
        self.permanents()
            .find(|o| o.controller == player && o.card.oracle_id.as_ref() == Some(card))
            .map(|o| o.id)
    }

    /// All permanents controlled by `player` with the given oracle id.
    pub fn find_all_on_battlefield(&self, player: PlayerId, card: &OracleId) -> Vec<ObjectId> {
        self.permanents()
            .filter(|o| o.controller == player && o.card.oracle_id.as_ref() == Some(card))
            .map(|o| o.id)
            .collect()
    }

    /// Finds a card in a player's graveyard by oracle id.
    pub fn find_in_graveyard(&self, player: PlayerId, card: &OracleId) -> Option<ObjectId> {
        self.player(player)
            .graveyard
            .iter()
            .copied()
            .find(|id| self.objects[id].card.oracle_id.as_ref() == Some(card))
    }

    /// Name-based variant of `find_in_hand` (for humans and tests).
    pub fn find_in_hand_named(&self, player: PlayerId, name: &str) -> Option<ObjectId> {
        self.player(player)
            .hand
            .iter()
            .copied()
            .find(|id| self.objects[id].card.name == name)
    }

    /// Name-based variant of `find_on_battlefield`; also finds tokens.
    pub fn find_on_battlefield_named(&self, player: PlayerId, name: &str) -> Option<ObjectId> {
        self.permanents()
            .find(|o| o.controller == player && o.card.name == name)
            .map(|o| o.id)
    }

    /// Name-based variant of `find_in_graveyard`.
    pub fn find_in_graveyard_named(&self, player: PlayerId, name: &str) -> Option<ObjectId> {
        self.player(player)
            .graveyard
            .iter()
            .copied()
            .find(|id| self.objects[id].card.name == name)
    }

    /// Rule 608.2i (looking back in time): how many spells `player` cast this turn match the filter, judged by
    /// the cards as they were cast.
    pub fn spells_cast_this_turn(
        &self,
        filter: &crate::target::ObjectFilter,
        player: PlayerId,
        source: Option<ObjectId>,
    ) -> i32 {
        crate::engine::history::count(
            self,
            &crate::event::EventFilter::new(crate::event::EventKind::SpellCast)
                .object(filter.clone()),
            crate::event::Window::ThisTurn,
            crate::engine::asker::Asker::new(player, source),
        )
    }

    /// Rule 305.2: how many lands `player` has played this turn.
    pub fn lands_played_this_turn(&self, player: PlayerId) -> u32 {
        self.history.this_turn.count(
            crate::event::EventKind::LandPlayed,
            |e| matches!(e, crate::event::GameEvent::LandPlayed { player: p, .. } if *p == player),
        ) as u32
    }

    /// Rule 121.1: how many cards `player` has drawn this turn.
    pub fn cards_drawn_this_turn(&self, player: PlayerId) -> u32 {
        self.history.this_turn.count(
            crate::event::EventKind::Drew,
            |e| matches!(e, crate::event::GameEvent::Drew { player: p, .. } if *p == player),
        ) as u32
    }

    /// Rules 724.1a / 724.9: who controls `player` now (themselves, if an
    /// effect gave them that), and since when: of several effects, the last
    /// one created is the one that works.
    fn player_controller(&self, player: PlayerId) -> Option<(PlayerId, u64)> {
        // Most positions have no such effect: then nothing is worked out.
        let searching = self.searching == Some(player);
        let controlled = |st: &StaticAbility| match st {
            StaticAbility::Controlled => true,
            StaticAbility::ControlledWhileSearching => searching,
            _ => false,
        };
        self.player_statics_with_sources(player, controlled)
            .into_iter()
            .next_back()
            .map(|(_, by, source)| {
                let since = source.and_then(|id| self.object(id));
                (by, since.map_or(0, |o| o.timestamp))
            })
    }

    /// Rule 724.5: who makes the choices and decisions `player` is allowed
    /// or told to make: the player controlling them, or themselves. The
    /// actions, the decisions (`Decision::player`) and priority all name
    /// `player`: only who chooses differs. Conceding is always `player`'s
    /// own (724.6).
    ///
    /// When two players control each other (one has the other they control
    /// cast Word of Command), the one who got control first makes every
    /// choice: the other's choices, those for the first player among them,
    /// were theirs already.
    pub fn decides_for(&self, player: PlayerId) -> PlayerId {
        let _layers = self.layer_session();
        match self.player_controller(player) {
            Some((by, since)) if by != player => match self.player_controller(by) {
                Some((back, earlier)) if back == player && earlier < since => player,
                _ => by,
            },
            _ => player,
        }
    }

    /// The other players `player` controls (rule 724).
    pub(crate) fn players_controlled_by(&self, player: PlayerId) -> Vec<PlayerId> {
        self.players_in_game()
            .filter(|p| *p != player)
            .filter(|p| {
                self.player_controller(*p)
                    .is_some_and(|(by, _)| by == player)
            })
            .collect()
    }

    /// Rule 400.11b: the cards `player` owns outside the game, for an effect
    /// that has them choose one. Rule 724.4: whoever controls them doesn't
    /// see those cards, so none can be chosen then.
    pub(crate) fn outside_to_choose(&self, player: PlayerId) -> &[CardDefinition] {
        match self.player_controller(player) {
            Some((by, _)) if by != player => &[],
            _ => &self.player(player).sideboard,
        }
    }

    /// Rules 122.1 / 122.6: `by` puts `n` counters of `kind` on `player`
    /// (poison, 122.1f; energy, 107.14: "you get {E}"; 122.6: the
    /// controller of the effect or of the infect source, 120.3b), unless
    /// they can't get counters (122.1f: "you can't get poison
    /// counters"); replacement effects may change
    /// how many (614.1a). Returns how many were put.
    pub(crate) fn give_player_counters(
        &mut self,
        player: PlayerId,
        kind: &crate::object::CounterKind,
        n: u32,
        by: PlayerId,
    ) -> u32 {
        if n == 0
            || self.player_cant(player, |event| match event {
                ProposedEvent::CountersPut {
                    counter,
                    on_players: Some(who),
                    ..
                } if counter.as_ref().is_none_or(|c| c == kind) => Some(*who),
                _ => None,
            })
        {
            return 0;
        }
        let n = crate::engine::resolve::doubled_counters(
            self,
            Target::Player(player),
            player,
            by,
            kind,
            n,
            crate::engine::resolve::CountersFrom::Effect,
        );
        if n == 0 {
            return 0;
        }
        *self
            .player_mut(player)
            .counters
            .entry(kind.clone())
            .or_insert(0) += n;
        self.log(crate::i18n::msg!(
            "log-player-counters",
            player = self.player_arg(player),
            counters = crate::engine::log::counters(n, kind)
        ));
        // Rules 122.6 / 603.2: counters put on a player are an event
        // ("whenever you put one or more counters on a permanent or
        // player").
        let total = self.player(player).counter(kind);
        crate::engine::triggers::fire(
            self,
            crate::event::GameEvent::PlayerCountersPut {
                player,
                counter: kind.clone(),
                count: n,
                by,
                total,
            },
        );
        n
    }

    /// The resolving spell, once its entry has been taken from `stack`.
    pub(crate) fn resolving_spell_off_stack(&self) -> Option<ObjectId> {
        let id = self.resolving.as_ref().filter(|r| r.spell)?.source;
        let on_stack = self.object(id)?.zone == Zone::Stack;
        let listed = self
            .stack
            .iter()
            .any(|e| e.is_spell() && e.source_object() == id);
        (on_stack && !listed).then_some(id)
    }

    /// Rule 408.3: whether `object` is a card in the command zone, not an
    /// emblem, a dungeon or what stands for a player's abilities.
    pub fn card_in_command_zone(&self, object: ObjectId) -> bool {
        self.object(object)
            .is_some_and(GameObject::is_card_in_command_zone)
    }

    /// Rules 114.1 / 113.1b: the emblems and what stands for the abilities
    /// effects gave players, whose abilities function in the command zone
    /// (a player's only while the effect that gave them is in effect: not
    /// before "your next turn"). Rule 113.6b: a card there too, when one of
    /// its static abilities says it works there
    /// (`GameObject::static_functions_here`).
    pub(crate) fn command_sources(&self) -> impl Iterator<Item = &GameObject> + '_ {
        self.command
            .iter()
            .filter_map(|id| self.object(*id))
            .filter(|o| {
                !o.is_card_in_command_zone()
                    || o.card.abilities.iter().any(Ability::works_in_command_zone)
            })
            .filter(|o| {
                !o.gives_player_abilities
                    || self
                        .effect_giving(o)
                        .is_some_and(|e| e.duration.in_effect(self))
            })
    }

    /// The effect that gave a player the abilities `holder` stands for.
    pub(crate) fn effect_giving(&self, holder: &GameObject) -> Option<&ContinuousEffect> {
        if !holder.gives_player_abilities {
            return None;
        }
        self.continuous_effects
            .iter()
            .find(|e| e.kind == ContinuousEffectKind::PlayerAbilities { holder: holder.id })
    }
}
