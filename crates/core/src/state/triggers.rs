//! Triggered abilities waiting for their event or to be put on the stack (rule 603).

use super::{CreatedBy, Duration, EffectOrigin, Roles, TapsForMana, is_zero_u32, taps_or_filter};
use crate::effect::Effect;
use crate::ids::{ObjectId, PlayerId};
use crate::target::{Target, TargetSpec};
use serde::{Deserialize, Serialize};

/// Rule 603.10: a triggered ability that doesn't look back in time ("put
/// into a graveyard from anywhere"), whose event has happened. Whether it
/// triggers is decided once the group of simultaneous events (603.2c) is
/// over, by what's on the battlefield then: the permanent it's an ability
/// of, and no "creatures dying don't cause abilities to trigger" static
/// (700.4, `StaticAbility::DyingDoesntTrigger`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct HeldTrigger {
    /// The permanents whose static would stop it.
    pub unless: Vec<ObjectId>,
    /// The permanent it's an ability of, if it's one's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permanent: Option<ObjectId>,
    /// How many abilities had triggered before it and were waiting
    /// (`GameState::pending_triggers`): its place among them.
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub place: u32,
    /// The event that caused it.
    pub event: crate::event::GameEvent,
    pub held: HeldAbility,
}

/// The triggered ability a `HeldTrigger` holds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[allow(clippy::large_enum_variant)]
pub enum HeldAbility {
    /// An ability of an object (rule 603.2).
    Ability {
        source: ObjectId,
        source_name: String,
        controller: PlayerId,
        ability: Box<crate::ability::TriggeredAbility>,
        index: Option<usize>,
        triggering: Option<Target>,
        triggering_player: Option<PlayerId>,
        event_amount: i32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        triggering_related: Option<Target>,
        /// Rule 603.2d: what makes it trigger an additional time
        /// (`PendingTrigger::doubled_by`).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        doubled_by: Vec<(ObjectId, u32)>,
    },
    /// A delayed triggered ability (rule 603.7), with what the event was
    /// about (the object, the player, the amount, the related object).
    Delayed {
        trigger: Box<DelayedTrigger>,
        triggering: Option<Target>,
        triggering_player: Option<PlayerId>,
        event_amount: i32,
        triggering_related: Option<Target>,
    },
}

/// Rule 603.7: a delayed triggered ability created by an effect, waiting
/// for the moment it triggers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct DelayedTrigger {
    /// What the ability that created it had triggered on.
    #[serde(default, skip_serializing_if = "Roles::is_empty")]
    pub outer_roles: Roles,
    pub controller: PlayerId,
    pub source: ObjectId,
    /// Rules 400.7 / 603.7c: for one a resolving ability created, the object
    /// that ability's "this" was then, which its own "this" means as long
    /// as it stays that object; `None`: its source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_found: Option<ObjectId>,
    pub source_name: String,
    pub at: DelayedAt,
    /// The objects/players the effect refers to, fixed when it was created.
    pub targets: Vec<Target>,
    pub effect: Effect,
    /// Rule 603.7b: "this turn": the ability expires at cleanup if it
    /// hasn't triggered.
    pub this_turn: bool,
    /// Rule 107.3n: the X of the spell or ability that created it, which X
    /// in its text means.
    #[serde(default)]
    pub x: u32,
    /// Rules 603.7 / 603.3d: its own targets ("whenever you attack this
    /// turn, target creature you control gets ..."), chosen as it's put on
    /// the stack; they come before the objects it was created about.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub target_specs: Vec<TargetSpec>,
    /// The turn it was created on (for "on your next turn").
    #[serde(default)]
    pub created_turn: u32,
    /// Rule 701.27g: how many times its source had transformed when it was
    /// created (it transforms its source only if it hasn't since).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_transformations: Option<u32>,
    /// The spell or ability that created it, for display; `None` for one
    /// a rule made (blitz, rebound) and in saves from before it was kept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<EffectOrigin>,
    /// Rule 116.2c: the key a special action that stops it names
    /// (`SpecialActionGrant::stops`), when one does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<u64>,
}

impl DelayedAt {
    /// "For as long as [lasts], [trigger], ..." (rules 603.7b, 611.2b).
    pub fn whenever_for_as_long_as(
        trigger: crate::ability::Trigger,
        lasts: crate::effect::ForAsLongAs,
    ) -> DelayedAt {
        DelayedAt::WheneverForAsLongAs {
            trigger: Box::new(trigger),
            lasts: Box::new(lasts),
            duration: None,
        }
    }
}

#[allow(clippy::large_enum_variant)]
#[derive(
    Clone,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum DelayedAt {
    /// "At the beginning of the next end step".
    NextEndStep,
    /// "At end of combat" (rule 511.2: as the end of combat step begins).
    EndOfCombat,
    /// "At the beginning of the next turn's upkeep".
    NextUpkeep,
    /// "For as long as [duration], whenever / at the beginning of each
    /// [trigger], ..." (rules 603.7b, 611.2b): it triggers each time until
    /// the duration ends, then it's gone. `duration` is `lasts` fixed as
    /// it's created (`None` in a card's text). Written with
    /// `DelayedAt::whenever_for_as_long_as(..)`.
    WheneverForAsLongAs {
        trigger: Box<crate::ability::Trigger>,
        lasts: Box<crate::effect::ForAsLongAs>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        duration: Option<Duration>,
    },
    /// "At the beginning of the next cleanup step" (rule 514.3a).
    NextCleanup,
    /// "When you lose control of [the object target at `target`]" (rule
    /// 603.10d: looks back in time).
    LoseControl { target: usize },
    /// "When you lose control of this [source]" (rules 603.7e: the source
    /// of a delayed trigger an ability creates is that ability's source;
    /// 603.10d: looks back in time): its controller stops controlling the
    /// source, by a control change or its leaving the battlefield.
    LoseControlOfSource,
    /// "When you next cast [filter] spell this turn": the spell is
    /// `Objects::Triggering` and its caster `PlayerRef::Triggering` for the
    /// effect.
    YouNextCast(crate::target::ObjectFilter),
    /// "Until end of turn, whenever [you tap / a player taps] [filter] for
    /// mana" (rule 603.7b: with a stated duration it triggers each time
    /// until then; 605.1b, 605.4a: a triggered mana ability, resolving at
    /// once): for the effect, the permanent is `Objects::Triggering` and the
    /// player who tapped it ("that player adds ...") `PlayerRef::Triggering`.
    /// (Saved as `YouTapForManaThisTurn` with the filter alone before it
    /// said who.)
    #[serde(alias = "YouTapForManaThisTurn")]
    TapsForManaThisTurn(#[serde(deserialize_with = "taps_or_filter")] TapsForMana),
    /// "When [it] dies / is put into exile" (leaves-the-battlefield, rule
    /// 603.6c), it being a target or the object just moved or created
    /// (`Objects::LastMoved`): for the effect, `Objects::Triggering`, and
    /// that same target, is the object it became in its new zone, which is
    /// only found there (603.6c, 603.7c).
    LeavesBattlefield {
        #[serde(deserialize_with = "crate::effect::object_or_saved_target")]
        target: crate::effect::Objects,
        to_graveyard: bool,
        to_exile: bool,
        /// "When [it] leaves the battlefield" (rule 603.6c): any other zone
        /// too (a hand, a library; a token, which then ceases to exist,
        /// 111.7).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        elsewhere: bool,
    },
    /// "Until your next turn, whenever [trigger], ..." (rule 603.7b: a delayed
    /// triggered ability with a stated duration triggers each time its event
    /// happens until then): it ends as its controller's next turn begins. The
    /// trigger is matched like a triggered ability of the source, and names
    /// what it's about the same way; its own targets are followed by the
    /// creating spell's or ability's, then the objects its previous
    /// instruction moved (603.7c).
    WheneverUntilYourNextTurn(Box<crate::ability::Trigger>),
    /// "Until the end of your next turn, whenever [trigger], ..." (rule
    /// 603.7b: a delayed triggered ability with a stated duration triggers
    /// each time its event happens until then): it ends in the cleanup step
    /// (514.2, 611.2a) of its controller's first turn after the one it was
    /// created in. Matched like `WheneverUntilYourNextTurn`.
    WheneverUntilEndOfYourNextTurn(Box<crate::ability::Trigger>),
    /// "[Whenever / at the beginning of ...] for the rest of the game"
    /// (rule 603.7b: a delayed triggered ability with a stated duration
    /// triggers each time its event happens until then): it never ends, and
    /// keeps the objects it was created about (603.7c).
    WheneverForRestOfGame(Box<crate::ability::Trigger>),
    /// "At the beginning of your next main phase" / "the next time
    /// [event]" (rule 603.7b: it triggers only once, the next time its event
    /// happens): the first event matching the trigger.
    NextTime(Box<crate::ability::Trigger>),
    /// "[Whenever ...] this turn" (rule 603.7b: a delayed triggered ability
    /// with a stated duration triggers each time its event happens until
    /// then): it ends in the cleanup step. Matched like
    /// `WheneverUntilYourNextTurn`.
    WheneverThisTurn(Box<crate::ability::Trigger>),
    /// "At the beginning of the end step on your next turn" (rule 603.7a):
    /// the first end step of a turn of its controller after the one it was
    /// created on.
    EndStepOfYourNextTurn,
    /// "At the beginning of that turn's end step" about an extra turn
    /// (rules 500.7, 603.7a): the end step of that extra turn only (its
    /// `ExtraTurn::id`). Written `None`: the extra turn the resolving spell
    /// or ability created most recently, fixed as the delayed trigger is
    /// created (603.7c).
    EndStepOfExtraTurn(Option<u64>),
    /// "At the beginning of that combat" about an additional combat phase
    /// (rules 500.8, 603.7a): the beginning of combat step of that phase
    /// only (its `TurnState::extra_combat_ids` entry). Written `None`: the
    /// combat phase the resolving spell or ability created most recently,
    /// fixed as the delayed trigger is created (603.7c).
    BeginningOfAddedCombat(Option<u64>),
    /// "At the beginning of [player]'s next end step" (rule 603.7a): the
    /// first end step of a turn of that player that begins after it was
    /// created (this turn's, if it's that player's turn and its end step
    /// hasn't begun). The player is fixed as the delayed trigger is created
    /// (603.7c: "that player", e.g. `PlayerRef::OwnerOfTarget(0)`), and
    /// saved as `PlayerRef::Specific`; with no such player, none is created.
    NextEndStepOf(crate::effect::PlayerRef),
    /// "At the beginning of [step] on your next turn" (rule 603.7a): that
    /// step of the first turn of its controller after the one it was
    /// created on (not an additional one this turn: "the declare attackers
    /// step on your next turn").
    StepOfYourNextTurn(crate::turn::Step),
    /// "At the beginning of [step] of [that player]'s next turn" (rule
    /// 603.7a): that step of the first turn of that player after the one it
    /// was created on ("the end step of that player's next turn", unlike
    /// "that player's next end step", `NextEndStepOf`). The player is fixed
    /// as it's created (603.7c), as for `NextEndStepOf`.
    StepOfNextTurnOf(crate::turn::Step, crate::effect::PlayerRef),
}

/// When a triggered ability that a spell or ability created triggers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub enum TriggersWhen {
    /// Rule 603.7: at a later moment.
    Delayed(DelayedAt),
    /// Rule 603.12: "when you do", as it's created.
    Reflexive,
    /// Rule 106.6: as the mana its creator made is spent.
    ManaSpent,
}

/// A triggered ability that has triggered but has not been put on the stack
/// yet (rule 603.3).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct PendingTrigger {
    /// Rule 603.2d: the "it triggers an additional time" abilities that
    /// applied to it, each as the permanent it's on and its place among that
    /// permanent's abilities: one that applies to several events of a "one
    /// or more" ability's group does so once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub doubled_by: Vec<(ObjectId, u32)>,
    /// For a delayed or reflexive trigger: what the ability that created it
    /// had triggered on, for the words its own event says nothing about.
    #[serde(default, skip_serializing_if = "Roles::is_empty")]
    pub outer_roles: Roles,
    pub controller: PlayerId,
    /// Rules 603.3d / 601.2c: the player who chooses its targets, when the
    /// ability says another player does ("its controller chooses target
    /// creature ..."); `None`: its controller.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_chooser: Option<PlayerId>,
    /// `ObjectId::NONE` for an ability with no source (rule 702.179d).
    pub source: ObjectId,
    /// Rules 400.7 / 603.7c: for one a resolving ability created, the object
    /// that ability's "this" was then, which its own "this" means as long
    /// as it stays that object; `None`: its source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_found: Option<ObjectId>,
    pub source_name: String,
    pub targets: Vec<TargetSpec>,
    pub effect: Effect,
    /// The object or player the trigger event was about, made available to
    /// the effect as the target index after the chosen targets.
    pub triggering: Option<Target>,
    /// A player the event was about ("that player"), after `triggering`.
    pub triggering_player: Option<PlayerId>,
    /// The other object or player the event was about
    /// (`GameEvent::related`: what became the target, the damage's source,
    /// the activated ability), after `triggering_player`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub triggering_related: Option<Target>,
    /// Rules 603.10a / 115.7: when `triggering` is a spell or ability on
    /// the stack, the objects it targeted as this ability triggered
    /// (`StackEntry::triggering_targets`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub triggering_targets: Option<crate::stack::RecordedTargets>,
    /// A number carried by the event (damage dealt, life gained).
    pub event_amount: i32,
    /// The excess damage in the event (`Amount::EventExcessDamage`).
    #[serde(default, skip_serializing_if = "crate::event::is_zero_i32")]
    pub event_excess: i32,
    /// The mana the triggering event spent (rules 603.2, 702.24a: "whenever
    /// its cumulative upkeep is paid, ... for each {B} or {R} spent this
    /// way"; `Amount::EventManaSpent`), or produced (106.12a: "whenever
    /// [a land] is tapped for mana"; `SourceRelation::ColorOfEventMana`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub event_mana: Vec<crate::mana::ManaType>,
    /// Rule 701.38: the votes the triggering event was about
    /// (`GameEvent::PlayersFinishedVoting`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub votes: Vec<crate::mechanics::vote::Vote>,
    /// The counters the triggering events put on what it's about, by kind
    /// (rules 122.6, 603.2c: "the same number and kind of counters",
    /// `Effect::PutThoseCounters`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub event_counters: Vec<(crate::object::CounterKind, u32)>,
    /// Targets fixed before the ability triggered (delayed triggers).
    pub preset_targets: Vec<Target>,
    /// Which ability of the source this is (for "once each turn" bookkeeping).
    pub ability_index: Option<usize>,
    /// Which one, whatever other abilities the source gains or loses.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ability_identity: Option<crate::object::AbilityIdentity>,
    /// The ability's oracle text, carried onto the stack for display.
    #[serde(default)]
    pub text: Option<String>,
    /// For a delayed or reflexive one, which has no text of its own: what
    /// created it, carried onto the stack for display.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_by: Option<Box<CreatedBy>>,
    /// Modes of a modal triggered ability; the chosen one replaces `effect`
    /// and `targets` as it is put on the stack.
    pub modes: Vec<crate::ability::SpellMode>,
    /// "Choose one that hasn't been chosen" (rule 700.2c).
    pub modes_once: bool,
    /// Rule 700.2d: how many modes are chosen ("Choose two —"); 0 or 1
    /// means one.
    #[serde(default)]
    pub modes_choose: u32,
    /// Rule 700.2b: "choose up to ...": fewer modes, none included, may be
    /// chosen.
    #[serde(default)]
    pub modes_up_to: bool,
    /// Rule 700.2d: "choose one or more" / "one or both": with
    /// `modes_up_to`, at least this many modes before stopping.
    #[serde(default)]
    pub modes_min: u32,
    /// "Choose one that hasn't been chosen this turn" (rule 700.2).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub modes_once_each_turn: bool,
    /// "Choose one at random" (rules 700.2, 700.2b): the mode is chosen
    /// at random as it's put on the stack.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub modes_at_random: bool,
    /// Rule 700.2d: "choose [up to] X", X computed as it's put on the stack
    /// (603.3c); `modes_choose` once it's known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modes_choose_amount: Option<crate::effect::Amount>,
    /// Rule 700.2d: the modes chosen so far, in order, while more are to
    /// be chosen.
    #[serde(default)]
    pub modes_chosen: Vec<usize>,
    /// The group of triggers its controller puts on the stack at the same
    /// time (rule 603.3b), carried onto `StackEntry::trigger_batch`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub batch: Option<u32>,
    /// The value of X the ability uses (a reflexive trigger keeps the X paid
    /// by the ability that created it).
    #[serde(default)]
    pub x: u32,
    /// Rule 603.2c: for a "whenever one or more ..." ability
    /// (`Trigger::OneOrMore`, `Trigger::OneOrMoreOnEach`), the group of
    /// simultaneous events it triggered on (`History::group`), so it
    /// doesn't trigger again for the others (about the same object or
    /// player, for `OneOrMoreOnEach`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<u32>,
    /// Rule 603.2c: for a "whenever one or more [objects] ..." ability, the
    /// objects its pattern matched among those simultaneous events: its
    /// `Objects::LastMoved` as it resolves ("them", "one of them"), their
    /// number its `Amount::EventAmount` ("that many").
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub group_objects: Vec<ObjectId>,
    /// The id its stack entry gets (`StackEntry::ability_id`), fixed as it
    /// triggers so an ability that triggers on its triggering (rule 603.2,
    /// `GameEvent::AbilityTriggered`) can refer to it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ability_id: Option<ObjectId>,
    /// Rule 701.27g: for a delayed trigger, how many times its source had
    /// transformed when it was created (otherwise that's counted as the
    /// ability goes on the stack).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_transformations: Option<u32>,
    /// Rule 702.165a: it's a backup ability, carried onto
    /// `StackEntry::backup`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub backup: bool,
    /// Rule 201.5a: the object whose effect granted the ability, for text
    /// naming it (`TriggeredAbility::granted_by`); carried onto the stack.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub granted_by: Option<ObjectId>,
}

impl PendingTrigger {
    /// What its event was about, by name.
    pub(crate) fn roles(&self) -> Roles {
        Roles {
            object: self.triggering,
            player: self.triggering_player,
            other: self.triggering_related,
        }
        .or(self.outer_roles)
    }
}
