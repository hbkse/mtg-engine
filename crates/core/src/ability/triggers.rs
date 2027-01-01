//! Triggered abilities and what they trigger on (rule 603).

use super::{DamageRecipient, FunctionsIn, SpellMode, Who, functions_in_or_saved_flag};
use crate::effect::{Amount, Condition, Effect};
use crate::event::{EventFilter, EventKind, EventPredicate};
use crate::mana::ManaType;
use crate::object::CounterKind;
use crate::target::{FilterZone, ObjectFilter, TargetSpec};
use serde::{Deserialize, Serialize};

/// Events a triggered ability can trigger on (rule 603). "This" is a filter
/// that only matches the source (`ObjectFilter::attached_self`). The effect
/// names what the event was about: the object is `Objects::Triggering` ("it",
/// "that creature"), the player `PlayerRef::Triggering`, and another object of
/// the same event `Objects::TriggeringOther`.
///
/// A trigger event is an event pattern, `Trigger::On` (rule 603.2); the
/// builders (`Trigger::dies`, `Trigger::casts`, ...) spell the usual ones.
/// The other variants are triggers that aren't a match of one event:
/// combat triggers that trigger per creature pair, state triggers,
/// modifiers and alternatives.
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
pub enum Trigger {
    /// "Whenever [event]" (rule 603.2: the ability triggers each time an event
    /// matching the pattern happens; 603.2c: once per event, or once for each
    /// object it matches of an event about several, 508.3a). What it is about
    /// is listed with each `GameEvent` kind.
    On(EventFilter),
    /// "Whenever [filter] attacks and isn't blocked" (rules 508.3f,
    /// 509.3g): triggers once blockers are declared, for each matching
    /// attacking creature no creature was declared to block. The attacker
    /// is the extra object, the defending player the extra player.
    AttacksAndIsntBlocked(ObjectFilter),
    /// "Whenever [filter] blocks" (rule 509.3a: once each combat, the
    /// blocker is the extra object) or, with `each_creature`, "whenever
    /// [filter] blocks a creature" (509.3b: once for each creature it
    /// blocks, that attacker is the extra object, and the blocker the one
    /// after it). Only declared blockers
    /// trigger it, not creatures put onto the battlefield blocking (509.4).
    /// `blocked`: "blocks a creature with [quality]" (509.3b, 509.3f: only
    /// for each blocked attacker matching it as the creature blocks; the
    /// blocker is `Objects::TriggeringOther` in it, "with lesser power").
    Blocks {
        what: ObjectFilter,
        each_creature: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        blocked: Option<ObjectFilter>,
    },
    /// "Whenever [filter] becomes blocked" (rule 509.3c: once, when an
    /// unblocked attacker becomes blocked; the attacker is the extra
    /// object) or, with `each_creature`, "whenever [filter] becomes blocked
    /// by a creature" (509.3d: once for each creature blocking it, that
    /// blocker is the extra object, and the attacker the one after it). `by`: "becomes blocked by a [quality]
    /// creature" (509.3d, 509.3f: only blockers matching it as they block;
    /// without `each_creature`, "by one or more [quality] creatures": once,
    /// if any of the blockers declared for it matches).
    BecomesBlocked {
        what: ObjectFilter,
        each_creature: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        by: Option<ObjectFilter>,
    },
    /// "Whenever [filter] is tapped for mana" (rule 106.12): with an effect
    /// that adds mana, a triggered mana ability (605.1b), which resolves
    /// at once without the stack (605.4a). The permanent is the extra
    /// object, its controller the extra player.
    TappedForMana(ObjectFilter),
    /// "Whenever [filter] is tapped for [type of] mana" (rule 106.12a: it
    /// triggers when such a mana ability resolves and produces that type of
    /// mana): "whenever you tap a land for {C}". Otherwise as
    /// `TappedForMana` (kept apart so states saved with that variant still
    /// load).
    TappedForManaOfType { what: ObjectFilter, mana: ManaType },
    /// "Whenever [filter] is tapped for mana of the chosen color" (rules
    /// 106.12a, 607.2d: the color chosen as this permanent entered), whoever
    /// taps it; nothing triggers while no color was chosen.
    TappedForManaOfChosenColor(ObjectFilter),
    /// "Whenever [filter]'s ability causes you to add one or more mana of
    /// the chosen color" (rules 605.1b, 607.2d): any ability of it, whoever
    /// controls it and tapped or not, that has this object's controller add
    /// mana; nothing triggers while no color was chosen.
    CausesYouToAddManaOfChosenColor(ObjectFilter),
    /// "Whenever [a creature] attacks a player alone" (rule 506.6: it's
    /// the only creature declared as an attacker attacking that player):
    /// the attacker is the extra object, the player the extra player.
    AttacksPlayerAlone(ObjectFilter),
    /// "Whenever [attacker] attack(s) [defender]" (rule 508.3e: creatures
    /// the first player controls are declared as attackers attacking the
    /// second; with `attacker: Who::Any`, "whenever [defender] is attacked",
    /// 508.3b): once for each player attacked, who is the extra player.
    AttacksPlayer { attacker: Who, defender: Who },
    /// "Whenever [filter] blocks N or more creatures" (rule 509.3e: counted
    /// as blockers are declared): the blocker is the extra object.
    BlocksAtLeast { what: ObjectFilter, n: u32 },
    /// "Whenever this Aura or Equipment becomes unattached from a
    /// permanent" (rule 603.10c: looks back in time, so it triggers even as
    /// the Aura or Equipment leaves the battlefield): that permanent is the
    /// extra object.
    BecomesUnattached,
    /// "Whenever [trigger] during [the active player's] [step]": the trigger
    /// event must happen during that step (of your turn, with `yours`).
    During {
        trigger: Box<Trigger>,
        step: crate::turn::Step,
        yours: bool,
    },
    /// "When [trigger] while [condition]" (rule 603.2): the condition is
    /// part of the trigger event, checked (for the ability's controller and
    /// source) only as the event happens, unlike an intervening "if" (rule
    /// 603.4, `TriggeredAbility::condition`), which is checked again as the
    /// ability resolves.
    While {
        trigger: Box<Trigger>,
        condition: Condition,
    },
    /// "When you cycle this card" (rule 702.29c): when its owner discards
    /// it to pay the cost of its cycling ability. It triggers from whatever
    /// zone the card winds up in.
    CycleThis,
    /// "When this card becomes plotted" (rules 702.170a / 702.170c): it
    /// can't trigger from the battlefield, so it functions in exile, where
    /// the card is as it becomes plotted (113.6k); controlled by the card's
    /// owner.
    BecomesPlotted,
    /// "When you discard this card" (rule 701.9a): it triggers from
    /// whatever zone the card winds up in, like "when you cycle this card"
    /// (702.29c), and not from a hidden zone (603.2f).
    DiscardThis,
    /// "When a spell or ability [an opponent] controls causes you to discard
    /// this card" (rules 701.9a, 603.2): like `DiscardThis`, when the
    /// discard was caused by a spell or ability whose controller `Who`
    /// describes (relative to the discarding player, the card's owner).
    DiscardThisCausedBy(Who),
    /// "Whenever [a player] discards one or more cards" (rules 701.9, 603.2c:
    /// once for the cards a player discards together): it triggers once
    /// for each player whose discards are waiting to go on the stack; the
    /// player is the extra player.
    DiscardsOneOrMore { who: Who },
    /// "Whenever one or more [objects] [event]" (rule 603.2c: an ability
    /// triggers only once each time its trigger event occurs): it triggers on
    /// the first event matching the pattern among events that happen at the
    /// same time (one instruction, cost or check of state-based actions,
    /// `History::group`), and not again for the others. The player the first
    /// event was about is `PlayerRef::Triggering`; for a pattern about
    /// objects, the objects it matched among those events are
    /// `Name::GROUP` to its effect ("them", "one of them") and their
    /// number is `Amount::EventAmount` ("that many"), except that for counters
    /// put on them it's the number of counters across those events ("whenever
    /// one or more loyalty counters are put on planeswalkers you control, put
    /// that many ..."); otherwise the amount is the first event's.
    OneOrMore(EventFilter),
    /// "Whenever [one or more ...] [on] a [permanent or player]" (rule 603.2c:
    /// one event may contain several occurrences): for the events matching the
    /// pattern that happen at the same time (`History::group`), once for each
    /// object or player they're about. "Whenever you put one or more counters
    /// on a permanent or player": counters of several kinds put on one
    /// permanent at once are one occurrence, a proliferate onto three
    /// permanents three. "Whenever one or more creatures you control deal
    /// combat damage to a player": once for each player dealt damage at the
    /// same time, whichever creatures dealt it. That object or player is what
    /// the trigger is about (`Objects::Triggering`, `PlayerRef::Triggering`),
    /// and `Amount::EventAmount` is the total of its
    /// events' amounts ("that much").
    OneOrMoreOnEach(EventFilter),
    /// "Whenever a [kind] counter is put on / removed from [filter]" (rule
    /// 603.2c: one event that puts or removes several counters contains
    /// several occurrences): a counter event matching the pattern triggers
    /// it once for each counter, each with `Amount::EventAmount` 1.
    EachCounter(EventFilter),
    /// "When [condition]" (rule 603.8): a state trigger, which triggers
    /// whenever the game state matches, but not again while it's waiting
    /// to go on the stack or on the stack.
    State(Condition),
    /// "Whenever a [permanent] [is in some state]" ("whenever a creature has
    /// four or more fuse counters on it", rule 603.8): a state trigger for
    /// each permanent matching the filter, which is `Objects::Triggering`.
    /// It doesn't trigger again for one while the ability is waiting to go
    /// on the stack or on the stack for that one.
    StateOfEach(ObjectFilter),
    /// "Whenever [event A] or [event B]" (rule 603.2: the ability triggers
    /// whenever an event matches its trigger event; 603.2c: once per
    /// event): any of these triggers, with what that one carries along.
    AnyOf(Vec<Trigger>),
    /// A chapter ability's trigger (rules 715.2, 107.15a): "{rN}—" means
    /// "when one or more lore counters are put onto this Saga, if the
    /// number of lore counters on it was less than N and became at least
    /// N"; with several numerals ("{rN1}, {rN2}—", 715.2c / 107.15b) it's
    /// one such ability per numeral, so it triggers once for each numeral
    /// crossed. Written with `Ability::chapter` (`mechanics::saga`).
    Chapter(Vec<u32>),
}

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
#[walk(node = triggered)]
pub struct TriggeredAbility {
    pub trigger: Trigger,
    /// Rule 603.4: an "intervening if" clause, checked both when the ability
    /// would trigger and when it resolves.
    pub condition: Option<Condition>,
    /// What it may target, including limits its text states after the
    /// effect (rule 603.1a).
    pub targets: Vec<TargetSpec>,
    pub effect: Effect,
    /// Rule 700.2 / 603.3c: a modal trigger's modes; the mode is chosen as
    /// the ability is put on the stack. Empty for non-modal triggers.
    pub modes: Vec<SpellMode>,
    /// "This ability triggers only once each turn" (rule 603.2h).
    pub once_per_turn: bool,
    /// "This ability triggers only twice each turn": how many times, when
    /// it's more than once (rule 603.2h). Written with
    /// `Ability::triggers_only_times_each_turn`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub times_per_turn: Option<u32>,
    /// "This ability triggers only once": once for the object's lifetime
    /// (rule 603.2; a new object, 400.7, may trigger it again). Written with
    /// `Ability::triggers_only_once`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub once_ever: bool,
    /// Rules 113.6 / 113.6b: the zone the ability functions from: the
    /// battlefield, or, when its text says so, a graveyard or exile ("if
    /// this card is exiled with an egg counter on it"). Saved before exile
    /// was possible as the flag `from_graveyard`, which still loads.
    #[serde(
        default,
        alias = "from_graveyard",
        deserialize_with = "functions_in_or_saved_flag",
        skip_serializing_if = "FunctionsIn::is_battlefield"
    )]
    pub functions_in: FunctionsIn,
    /// "Choose one that hasn't been chosen" (rule 700.2c).
    pub modes_once: bool,
    /// Rule 700.2d: how many modes are chosen ("Choose two —"); 0 or 1
    /// means one.
    #[serde(default)]
    pub choose: u32,
    /// The ability's oracle text, for display on the stack: written on the
    /// card with `Ability::with_text`, or set by a keyword's builder.
    #[serde(default)]
    pub text: Option<String>,
    /// "[You may do X.] Do this only once each turn" (rule 603.2h): it
    /// triggers only if its controller hasn't done X this turn; the effect
    /// records doing it with `Effect::DoneOnceThisTurn`.
    #[serde(default)]
    pub do_only_once_each_turn: bool,
    /// "Choose up to [one / N] —" (rule 700.2b): its controller may choose
    /// no mode (or stop before N), and with none the ability is removed from
    /// the stack.
    #[serde(default)]
    pub choose_up_to: bool,
    /// "Choose one that hasn't been chosen this turn" (rule 700.2): like
    /// `modes_once`, but only this turn's choices count.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub modes_once_each_turn: bool,
    /// "Choose one at random —" (rules 700.2, 700.2b): the mode is chosen
    /// as the ability is put on the stack, at random among the modes that
    /// can be chosen, by no player (`state.rng`). Written with
    /// `Ability::modes_at_random`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub modes_at_random: bool,
    /// Rule 700.2d: "choose [up to] X —", X computed as the ability is put
    /// on the stack (603.3c, 608.2h); it replaces `choose`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub choose_amount: Option<Amount>,
    /// Rule 700.2d: "choose one or both" / "one or more —": at least this
    /// many modes (with `choose_up_to`, up to `choose`). Equal to `choose`
    /// with `choose_up_to`: "you may choose N", none or all N
    /// (`Ability::choosing_all_or_none`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub choose_min: Option<u32>,
    /// Rules 603.3d / 601.2c: "[player] chooses target ...": the first
    /// player this denotes as the ability triggers chooses its targets. The
    /// target descriptions still mean the ability's controller by "you" and
    /// "an opponent" (rule 109.5: "target creature card of an opponent's
    /// choice from your graveyard"), so what the text says about the choosing
    /// player names them as the trigger event does ("target creature that
    /// player controls": `ControllerFilter::TriggeringPlayer`). `None`: its
    /// controller.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub targets_chosen_by: Option<crate::effect::PlayerRef>,
    /// Rule 702.21a: this is a ward ability (set by `Ability::ward` and
    /// `Ability::ward_with`), for "ward abilities of those creatures don't
    /// trigger" (`StaticAbility::WardDoesntTrigger`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ward: bool,
    /// Rule 702.165a: this is a backup ability (set by
    /// `CardDefinition::with_backup`), for "becomes the target of a backup
    /// ability" (`EventPredicate::BackupAbility`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub backup: bool,
    /// Rule 702.45a: this is a bushido ability (set by `Ability::bushido`
    /// and `Ability::bushido_x`), for "each point of bushido it has"
    /// (`Quantity::TotalBushido`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub bushido: bool,
    /// Rules 603.3d / 107.3: "where X is [amount]", X computed as the
    /// ability triggers, for its targets' restrictions and its effect
    /// (`Amount::X`). An ability that looks back in time (603.10a) counts
    /// the permanents on the battlefield as it was right before the event,
    /// the ones that left it then included. Written with
    /// `Ability::with_x_is`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub x_is: Option<Amount>,
    /// Rule 201.5a: the object whose effect granted this ability, which
    /// the ability's text may name ("you may sacrifice [the Equipment]":
    /// `ObjectFilter::granting_source`); set as it's granted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub granted_by: Option<crate::ids::ObjectId>,
}

impl TriggeredAbility {
    /// Rule 603.2h: how many times it may trigger each turn, if its text
    /// limits it.
    pub(crate) fn limit_each_turn(&self) -> Option<u32> {
        self.times_per_turn
            .or_else(|| self.once_per_turn.then_some(1))
    }

    /// A non-modal triggered ability with no restrictions; builders adjust
    /// the rest.
    pub(super) fn new(trigger: Trigger, targets: Vec<TargetSpec>, effect: Effect) -> Self {
        TriggeredAbility {
            trigger,
            condition: None,
            // Rule 601.2c: a target after "up to N target ...".
            targets: TargetSpec::places(targets),
            effect,
            modes: vec![],
            once_per_turn: false,
            times_per_turn: None,
            once_ever: false,
            functions_in: FunctionsIn::Battlefield,
            modes_once: false,
            choose: 0,
            text: None,
            do_only_once_each_turn: false,
            choose_up_to: false,
            modes_once_each_turn: false,
            modes_at_random: false,
            choose_amount: None,
            choose_min: None,
            targets_chosen_by: None,
            ward: false,
            backup: false,
            bushido: false,
            x_is: None,
            granted_by: None,
        }
    }
}

impl Trigger {
    /// Rules 603.6c / 603.10a: a leaves-the-battlefield trigger condition,
    /// which looks back in time ("whenever a creature you control dies"),
    /// also as one alternative of "whenever [A] or [B]" (603.2c: "whenever
    /// this creature enters or another creature you control dies").
    pub fn is_leaves_the_battlefield(&self) -> bool {
        match self {
            Trigger::AnyOf(list) => list.iter().any(Trigger::is_leaves_the_battlefield),
            Trigger::On(f) | Trigger::OneOrMore(f) | Trigger::OneOrMoreOnEach(f) => {
                f.is_leaves_the_battlefield()
            }
            Trigger::During { trigger, .. } | Trigger::While { trigger, .. } => {
                trigger.is_leaves_the_battlefield()
            }
            _ => false,
        }
    }

    /// Rule 603.10a: a zone-change trigger condition that looks back in
    /// time ([`EventFilter::looks_back`]), also as one alternative of
    /// "whenever [A] or [B]" (603.2c).
    pub fn looks_back(&self) -> bool {
        match self {
            Trigger::AnyOf(list) => list.iter().any(Trigger::looks_back),
            Trigger::On(f) | Trigger::OneOrMore(f) | Trigger::OneOrMoreOnEach(f) => f.looks_back(),
            Trigger::During { trigger, .. } | Trigger::While { trigger, .. } => {
                trigger.looks_back()
            }
            _ => false,
        }
    }

    /// Rules 601.3 / 603.2: a trigger condition about a card played by its
    /// source's own permission (`Trigger::plays_with_its_permission`).
    pub(crate) fn is_own_permission_used(&self) -> bool {
        match self {
            Trigger::AnyOf(list) => list.iter().any(Trigger::is_own_permission_used),
            Trigger::On(f) | Trigger::OneOrMore(f) | Trigger::OneOrMoreOnEach(f) => {
                f.when.contains(&EventPredicate::PlayedBySourcesPermission)
            }
            Trigger::During { trigger, .. } | Trigger::While { trigger, .. } => {
                trigger.is_own_permission_used()
            }
            _ => false,
        }
    }

    /// Rule 603.10d: a trigger condition about losing control of a
    /// permanent, which looks back in time
    /// ([`EventFilter::is_losing_control`]).
    pub fn is_losing_control(&self) -> bool {
        match self {
            Trigger::AnyOf(list) => list.iter().any(Trigger::is_losing_control),
            Trigger::On(f) | Trigger::OneOrMore(f) | Trigger::OneOrMoreOnEach(f) => {
                f.is_losing_control()
            }
            Trigger::During { trigger, .. } | Trigger::While { trigger, .. } => {
                trigger.is_losing_control()
            }
            _ => false,
        }
    }

    /// "When this permanent enters".
    pub fn this_enters() -> Trigger {
        Trigger::enters(ObjectFilter::attached_self())
    }
    /// "When this creature dies".
    pub fn this_dies() -> Trigger {
        Trigger::dies(ObjectFilter::attached_self())
    }
    /// "When this permanent leaves the battlefield".
    pub fn this_leaves() -> Trigger {
        Trigger::leaves_battlefield(ObjectFilter::attached_self())
    }
    /// "When this card is put into [to] from [from]" ("when this card is
    /// put into your hand from your graveyard"). Rule 603.10a: a card
    /// leaving a graveyard looks back, so its abilities that work in the
    /// graveyard (`Ability::triggered_from_graveyard`) see it leave.
    pub fn this_card_moves(
        from: crate::target::FilterZone,
        to: crate::target::FilterZone,
    ) -> Trigger {
        Trigger::On(
            EventFilter::new(crate::event::EventKind::ZoneChange)
                .object(ObjectFilter::in_zone(crate::target::FilterZone::Any).this())
                .from(from)
                .to(to),
        )
    }
    /// "Whenever this creature attacks".
    pub fn this_attacks() -> Trigger {
        Trigger::attacks(ObjectFilter::attached_self())
    }
    /// "At the beginning of your upkeep".
    pub fn your_upkeep() -> Trigger {
        Trigger::step_begins(crate::turn::Step::Upkeep, Who::You)
    }
    /// "At the beginning of your end step" (rule 513.1a: older "at end of
    /// turn" wording means this).
    pub fn your_end_step() -> Trigger {
        Trigger::step_begins(crate::turn::Step::End, Who::You)
    }
    /// "When you cast this spell" (rule 113.6k: it triggers from the
    /// stack, for the spell itself).
    pub fn you_cast_this_spell() -> Trigger {
        Trigger::casts(Who::You, ObjectFilter::spell().this())
    }
    /// "Whenever you cast [filter] spell".
    pub fn you_cast(spell: ObjectFilter) -> Trigger {
        Trigger::casts(Who::You, spell)
    }
    /// "Whenever this creature deals combat damage to a player".
    pub fn this_deals_combat_damage_to_player() -> Trigger {
        Trigger::deals_damage(
            ObjectFilter::attached_self(),
            Some(true),
            DamageRecipient::Player(Who::Any),
        )
    }

    /// "Whenever [filter] enters" (rule 603.6a; 700.15: "enters" is short
    /// for "enters the battlefield"), e.g. "this permanent", "another
    /// creature you control" or landfall's "a land you control". The
    /// entering permanent is the extra object.
    pub fn enters(what: ObjectFilter) -> Trigger {
        Trigger::On(EventFilter::enters(what))
    }
    /// "Whenever [filter] dies" (rules 603.6c, 603.10a): the filter is
    /// checked against the creature as it last existed on the battlefield.
    /// The card in the graveyard is the extra object, its controller the
    /// extra player.
    pub fn dies(what: ObjectFilter) -> Trigger {
        Trigger::On(EventFilter::dies(what))
    }
    /// "When you sacrifice [filter]" (rule 701.21, looking back per 603.10a).
    pub fn sacrificed(what: ObjectFilter) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::Sacrificed).object(what))
    }
    /// "When [filter] leaves the battlefield" (rules 603.6c, 603.10a): a
    /// leaves-the-battlefield ability looks back in time, so the filter is
    /// checked against the permanent as it last existed and the source's
    /// own ability triggers too. The object in its new zone is the extra
    /// object, its last controller the extra player.
    pub fn leaves_battlefield(what: ObjectFilter) -> Trigger {
        Trigger::On(EventFilter::leaves_battlefield(what))
    }
    /// "Whenever [filter] leaves the battlefield without dying" (rules
    /// 603.6c, 700.4): to any zone but a graveyard, looking back like
    /// `leaves_battlefield`. "Whenever one or more [filter] leave the
    /// battlefield without dying" is `Trigger::OneOrMore` of
    /// `EventFilter::leaves_battlefield_without_dying`.
    pub fn leaves_battlefield_without_dying(what: ObjectFilter) -> Trigger {
        Trigger::On(EventFilter::leaves_battlefield_without_dying(what))
    }
    /// "Whenever [filter] attacks" (rule 508.3a: once for each matching
    /// attacker, which is the extra object). With a "you control" filter,
    /// "whenever you attack with [a creature]" (508.3c).
    pub fn attacks(what: ObjectFilter) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::Attacked).object(what))
    }
    /// "Whenever you attack [with N or more creatures]" (rule 508.3d).
    pub fn attack(who: Who, min_attackers: u32) -> Trigger {
        Trigger::On(
            EventFilter::attacked(who).with(EventPredicate::AmountAtLeast(min_attackers as i32)),
        )
    }
    /// "Whenever you attack with N or more [filter] creatures" (rules 508.1,
    /// 603.2): once for the declaration, counting only matching attackers.
    pub fn attack_with(who: Who, attackers: ObjectFilter, n: u32) -> Trigger {
        Trigger::On(
            EventFilter::attacked(who).with(EventPredicate::ObjectsAtLeast {
                filter: attackers,
                n,
            }),
        )
    }
    /// "Whenever [filter] attacks alone" (rule 506.5: it's the only
    /// creature declared as an attacker): the attacker is the extra object.
    pub fn attacks_alone(what: ObjectFilter) -> Trigger {
        Trigger::On(
            EventFilter::new(EventKind::Attacked)
                .with(EventPredicate::AmountAtMost(1))
                .object(what),
        )
    }
    /// "At the beginning of [your / each player's] [step]" (rule 603.2b):
    /// the step's active player is the extra player.
    pub fn step_begins(step: crate::turn::Step, who: Who) -> Trigger {
        Trigger::On(
            EventFilter::new(EventKind::StepBegan)
                .with(EventPredicate::Step(step))
                .by(who),
        )
    }
    /// "At the beginning of [player]'s [step]", the player named by a
    /// reference ("the chosen player's upkeep", "enchanted creature's
    /// controller's upkeep").
    pub fn step_begins_of(step: crate::turn::Step, player: crate::effect::PlayerRef) -> Trigger {
        Trigger::On(
            EventFilter::new(EventKind::StepBegan)
                .with(EventPredicate::Step(step))
                .with(EventPredicate::PlayerIs(player)),
        )
    }
    /// "Whenever [you / an opponent / a player] cast(s) [filter] spell"
    /// (rule 601.2i): the spell is the extra object, the caster the extra
    /// player.
    pub fn casts(who: Who, spell: ObjectFilter) -> Trigger {
        Trigger::On(EventFilter::cast(who, spell))
    }
    /// "When you [play a card this object's own static ability lets you]"
    /// ("Once each turn, you may cast ... from the top of your library. When
    /// you do, ..."; rules 601.2i, 305.1): the spell cast or the land played
    /// is the extra object.
    pub fn plays_with_its_permission() -> Trigger {
        let used = |kind| {
            Trigger::On(EventFilter::new(kind).with(EventPredicate::PlayedBySourcesPermission))
        };
        Trigger::AnyOf(vec![
            used(EventKind::SpellCast),
            used(EventKind::LandPlayed),
        ])
    }
    /// "Whenever [who] copies a [filter] spell" (rule 707.10,
    /// `GameEvent::SpellCopied`): the copy is the extra object, its
    /// controller the extra player.
    pub fn copies(who: Who, spell: ObjectFilter) -> Trigger {
        Trigger::On(EventFilter::copied(who, spell))
    }
    /// "Whenever [who] cast(s) or copies a [filter] spell" (rules 707.10,
    /// 603.2; the magecraft ability word, 207.2c): a cast (601.2i) or a
    /// copy put onto the stack (707.10, `GameEvent::SpellCopied`). The
    /// spell or copy is the extra object, its caster or controller the
    /// extra player.
    pub fn casts_or_copies(who: Who, spell: ObjectFilter) -> Trigger {
        Trigger::AnyOf(vec![
            Trigger::On(EventFilter::cast(who, spell.clone())),
            Trigger::On(EventFilter::copied(who, spell)),
        ])
    }
    /// "Whenever [who] cast(s) [their / your] [nth] [filter] spell each
    /// turn" (rule 601.2i): the spell is the nth matching spell that player
    /// cast this turn. The spell is the extra object, the caster the extra
    /// player.
    pub fn casts_nth(who: Who, spell: ObjectFilter, nth: u32) -> Trigger {
        Trigger::On(EventFilter::cast(who, spell).nth(nth))
    }
    /// "Whenever [filter] becomes the target of a spell or ability [an
    /// opponent] controls" (ward, 702.21a): the spell or ability is the
    /// extra object, its controller the extra player.
    pub fn targeted(what: ObjectFilter, by: Who) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::Targeted).object(what).by(by))
    }
    /// "Whenever [filter] deals N or more damage" (rules 120.4d / 603.2c):
    /// all the damage a source deals at once (one instruction or combat
    /// damage step, to however many recipients) counted together, once
    /// (`GameEvent::SourceDealtDamage`); the source is the extra object,
    /// the total `Amount::EventAmount`.
    pub fn deals_damage_at_least(source: ObjectFilter, n: i32) -> Trigger {
        Trigger::On(
            EventFilter::new(EventKind::SourceDealtDamage)
                .source(source)
                .with(EventPredicate::AmountAtLeast(n)),
        )
    }
    /// "Whenever [filter] deals [combat / noncombat] damage to [a player /
    /// an opponent / a creature / anything]": the source is the extra
    /// object (the creature dealt damage, for `DamageRecipient::Creature`),
    /// the player (if any) the extra player, the damage
    /// `Amount::EventAmount` (rule 120.9: only the damage that source
    /// dealt). Rules 510.2 / 603.2c: dealing damage to anything is one
    /// event for all the damage the source deals at the same time (split
    /// among blockers, or one instruction to several recipients), so
    /// `DamageRecipient::Anything` triggers once, on the total.
    pub fn deals_damage(
        source: ObjectFilter,
        combat: Option<bool>,
        to: DamageRecipient,
    ) -> Trigger {
        let kind = match to {
            DamageRecipient::Anything => EventKind::SourceDealtDamage,
            _ => EventKind::DamageDealt,
        };
        let mut f = EventFilter::new(kind).source(source);
        if let Some(c) = combat {
            f = f.with(EventPredicate::Combat(c));
        }
        match to {
            DamageRecipient::Player(who) => f = f.by(who),
            DamageRecipient::Creature => f = f.object(ObjectFilter::creature()),
            DamageRecipient::Anything => {}
        }
        Trigger::On(f)
    }
    /// "Whenever [you / an opponent] gain(s) life [for the first time each
    /// turn]": the amount is `Amount::EventAmount`, the player the extra
    /// player.
    pub fn gains_life(who: Who, first_each_turn: bool) -> Trigger {
        let f = EventFilter::life_gained(who);
        Trigger::On(if first_each_turn { f.nth(1) } else { f })
    }
    /// "Whenever damage that would be dealt to [you] is prevented" (rule
    /// 615.13): the amount prevented is `Amount::EventAmount`, the player
    /// the extra player.
    pub fn damage_prevented(who: Who) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::DamagePrevented).by(who))
    }
    /// "Whenever [an opponent] loses life": the amount is
    /// `Amount::EventAmount`, the player the extra player.
    pub fn loses_life(who: Who) -> Trigger {
        Trigger::On(EventFilter::life_lost(who))
    }
    /// "Whenever [you / an opponent] draw(s) a card" / "your second card
    /// each turn" (`nth`): the player is the extra player.
    pub fn draws(who: Who, nth: Option<u32>) -> Trigger {
        let f = EventFilter::drew(who);
        Trigger::On(match nth {
            Some(n) => f.nth(n),
            None => f,
        })
    }
    /// "Whenever [an opponent] discards a card" (rule 701.9): the card in
    /// the graveyard is the extra object, the player the extra player.
    pub fn discards(who: Who) -> Trigger {
        Trigger::On(EventFilter::discarded(who))
    }
    /// "Whenever [a player] put(s) one or more [kind] counters on
    /// [filter]" (`by`, rule 122.6a; `Who::Any` for "whenever ... are
    /// put on"): the permanent is the extra object, the number
    /// `Amount::EventAmount`.
    pub fn counters_put(on: ObjectFilter, counter: CounterKind, by: Who) -> Trigger {
        Trigger::On(
            EventFilter::new(EventKind::CountersPut)
                .object(on)
                .with(EventPredicate::Counter(counter))
                .by(by),
        )
    }
    /// "Whenever one or more [kind] counters are removed from [filter]" /
    /// "when the last [kind] counter is removed from [filter]" (`last`):
    /// the object is the extra object, the number removed
    /// `Amount::EventAmount`.
    pub fn counters_removed(from: ObjectFilter, counter: CounterKind, last: bool) -> Trigger {
        let f = EventFilter::new(EventKind::CountersRemoved)
            .object(from)
            .with(EventPredicate::Counter(counter));
        Trigger::On(if last {
            f.with(EventPredicate::LastCounter)
        } else {
            f
        })
    }
    /// "When you remove the last [kind] counter from [filter]" (rules
    /// 122.1 / 603.2): only when the ability's controller removed it — paid
    /// a cost removing it or controlled the effect that did
    /// (`GameEvent::CountersRemoved`'s `by`).
    pub fn you_remove_last_counter(from: ObjectFilter, counter: CounterKind) -> Trigger {
        Trigger::On(
            EventFilter::new(EventKind::CountersRemoved)
                .object(from)
                .with(EventPredicate::Counter(counter))
                .with(EventPredicate::LastCounter)
                .by(Who::You),
        )
    }
    /// "Whenever a [kind] counter is removed from [filter]" (rule 603.2c:
    /// once for each counter removed): the object is the extra object.
    pub fn a_counter_removed(from: ObjectFilter, counter: CounterKind) -> Trigger {
        Trigger::EachCounter(
            EventFilter::new(EventKind::CountersRemoved)
                .object(from)
                .with(EventPredicate::Counter(counter)),
        )
    }
    /// "Whenever [a player puts] a [kind] counter [is put] on [filter]"
    /// (rules 122.6a, 603.2c: once for each counter put): the permanent is
    /// the extra object.
    pub fn a_counter_put(on: ObjectFilter, counter: CounterKind, by: Who) -> Trigger {
        Trigger::EachCounter(
            EventFilter::new(EventKind::CountersPut)
                .object(on)
                .with(EventPredicate::Counter(counter))
                .by(by),
        )
    }
    /// "When the Nth [kind] counter is put on [filter]" (rule 122.7): it had
    /// fewer than N before the counters were put on it and N or more after.
    pub fn nth_counter_put(on: ObjectFilter, counter: CounterKind, n: u32) -> Trigger {
        Trigger::On(
            EventFilter::new(EventKind::CountersPut)
                .object(on)
                .with(EventPredicate::Counter(counter))
                .with(EventPredicate::NthCounter(n)),
        )
    }
    /// "Whenever [filter] becomes tapped" (rule 701.26a): the permanent is
    /// the extra object.
    pub fn becomes_tapped(what: ObjectFilter) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::Tapped).object(what))
    }
    /// "Whenever [filter] becomes untapped" (rule 701.26b).
    pub fn becomes_untapped(what: ObjectFilter) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::Untapped).object(what))
    }
    /// "Whenever [filter] phases out" (rule 603.10b: it looks back in
    /// time), directly or indirectly (702.26g).
    pub fn phases_out(what: ObjectFilter) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::PhasedOut).object(what))
    }
    /// "Whenever [filter] phases in" (rule 702.26c).
    pub fn phases_in(what: ObjectFilter) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::PhasedIn).object(what))
    }
    /// "Whenever [filter Vehicle] becomes crewed" (rule 702.122): as its
    /// crew ability resolves; the Vehicle is the extra object, and
    /// `Amount::EventAmount` how many creatures crewed it.
    pub fn becomes_crewed(what: ObjectFilter) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::Crewed).object(what))
    }
    /// "When [filter card] is put into [a] graveyard from [zone]": the card
    /// in the graveyard is the extra object. A trigger that can't happen on
    /// the battlefield ("from your library") works from the graveyard
    /// (rule 113.6k; the ability is `from_graveyard`).
    pub fn put_into_graveyard_from(what: ObjectFilter, from: FilterZone) -> Trigger {
        Trigger::On(
            EventFilter::new(EventKind::ZoneChange)
                .from(from)
                .to(FilterZone::Graveyard)
                .object(what),
        )
    }
    /// "Whenever a spell or ability [you] control(s) counters a spell"
    /// (rule 603.10e: looks back at the countered spell): the spell
    /// is the extra object.
    pub fn counters_spell(who: Who) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::SpellCountered).by(who))
    }
    /// "Whenever a mana ability of [filter] resolves" (rule 608.2p: it
    /// triggers once the ability has resolved; 605.1b: it isn't itself a
    /// mana ability unless it adds mana): the amount of mana it produced is
    /// `Amount::EventAmount`.
    pub fn mana_ability_resolves(source: ObjectFilter) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::ManaAbilityResolved).source(source))
    }
    /// "Whenever you reveal a [filter] card this way" (rules 603.11 /
    /// 607.2h): linked to this object's `RevealFirstDrawEachTurn`, it
    /// triggers only on cards revealed because of that static ability.
    pub fn revealed_this_way(what: ObjectFilter) -> Trigger {
        Trigger::On(
            EventFilter::new(EventKind::RevealedAsDrawn)
                .source(ObjectFilter::attached_self())
                .object(what),
        )
    }
    /// "Whenever [who] shuffles their library" (rules 701.24e-f: even a
    /// library of zero or one cards; once per shuffle).
    pub fn shuffles(who: Who) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::Shuffled).by(who))
    }
    /// "Whenever [who] scry" (rule 701.22d): once the scry is complete,
    /// even if some or all of it was impossible; never for scry 0 (701.22b).
    pub fn scries(who: Who) -> Trigger {
        Trigger::On(EventFilter::scried(who))
    }
    /// "Whenever [who] surveil" (rule 701.25d): once the surveil is
    /// complete, even if some or all of it was impossible; never for surveil
    /// 0 (701.25c).
    pub fn surveils(who: Who) -> Trigger {
        Trigger::On(EventFilter::surveilled(who))
    }
    /// "Whenever [who] get(s) one or more [kind] counters" (rule 122.6: the
    /// player the counters are put on, whoever puts them; "whenever you get
    /// one or more {E}", 107.14): once for each instruction giving them
    /// (603.2c), however many it gives.
    pub fn gets_counters(who: Who, counter: CounterKind) -> Trigger {
        Trigger::On(
            EventFilter::new(EventKind::CountersPut)
                .with(EventPredicate::CountersOnPlayer(who))
                .with(EventPredicate::Counter(counter)),
        )
    }
    /// "Whenever [who] proliferate(s)" (rule 701.34a): once for each
    /// proliferate, even one in which nothing was chosen.
    pub fn proliferates(who: Who) -> Trigger {
        Trigger::On(EventFilter::proliferated(who))
    }
    /// "When one or more of [who] are dealt combat damage" (rules 510.2:
    /// combat damage is dealt simultaneously; 603.2c: "one or more"
    /// triggers once for the whole event): once per combat damage step in
    /// which damage was dealt to such a player.
    pub fn players_dealt_combat_damage(who: Who) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::PlayersDealtCombatDamage).by(who))
    }
    /// "Whenever [you / a player] activate(s) an ability [that isn't a mana
    /// ability]" or, with `loyalty_only`, "a loyalty ability" (rules 602.2b
    /// / 601.2i: it triggers once the ability is activated; 606.2: an
    /// ability with a loyalty symbol in its cost). The player is the extra
    /// player; `Amount::EventAmount` is the number of loyalty counters
    /// removed to activate it (606.4).
    pub fn activates_ability(who: Who, loyalty_only: bool) -> Trigger {
        let f = EventFilter::new(EventKind::AbilityActivated).by(who);
        Trigger::On(if loyalty_only {
            f.with(EventPredicate::LoyaltyAbility)
        } else {
            f
        })
    }
    /// "Whenever [who] searches [their / a] library" (rule 701.23a; with
    /// `own`, only their own library): the searching player is the extra
    /// player.
    pub fn searches_library(who: Who, own: bool) -> Trigger {
        let f = EventFilter::new(EventKind::Searched).by(who);
        Trigger::On(if own {
            f.with(EventPredicate::OwnLibrary)
        } else {
            f
        })
    }
    /// "Whenever [filter] is dealt damage" (rules 120.3, 603.2c): once for
    /// each permanent dealt damage, for all the damage dealt to it at the
    /// same time, however many sources dealt it
    /// (`GameEvent::RecipientDealtDamage`); the permanent is the extra
    /// object, the total damage `Amount::EventAmount`.
    pub fn dealt_damage(what: ObjectFilter) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::RecipientDealtDamage).object(what))
    }
    /// "Whenever [who] is/are dealt [combat / noncombat] damage" (rules 120.3,
    /// 603.2c): once for each player dealt damage, for all the damage dealt to
    /// them at the same time (`GameEvent::RecipientDealtDamage`); the player
    /// is `PlayerRef::Triggering`, the total damage `Amount::EventAmount`.
    /// "Whenever a source deals damage to [who]" is per source:
    /// `EventFilter::player_dealt_damage` with a `source`.
    pub fn player_dealt_damage(who: Who, combat: Option<bool>) -> Trigger {
        let f = EventFilter::new(EventKind::RecipientDealtDamage).by(who);
        Trigger::On(match combat {
            Some(c) => f.with(EventPredicate::Combat(c)),
            None => f,
        })
    }

    /// "Whenever [filter] is tapped for [type of] mana" (rule 106.12a): the
    /// permanents, the type of mana, if it names one, and what must be true
    /// meanwhile.
    /// `chosen_color` is the trigger source's chosen color (rule 607.2d).
    pub(crate) fn tapped_for_mana(
        &self,
        chosen_color: Option<crate::mana::Color>,
    ) -> Option<TappedForMana<'_>> {
        let tapped = |what, mana| TappedForMana {
            what,
            mana,
            during: vec![],
            by_any_ability: false,
        };
        match self {
            Trigger::TappedForMana(what) => Some(tapped(what, None)),
            Trigger::TappedForManaOfType { what, mana } => Some(tapped(what, Some(*mana))),
            Trigger::TappedForManaOfChosenColor(what) => {
                chosen_color.map(|c| tapped(what, Some(ManaType::from_color(c))))
            }
            Trigger::CausesYouToAddManaOfChosenColor(what) => chosen_color.map(|c| TappedForMana {
                by_any_ability: true,
                ..tapped(what, Some(ManaType::from_color(c)))
            }),
            Trigger::While { trigger, condition } => {
                let mut t = trigger.tapped_for_mana(chosen_color)?;
                t.during.push(condition);
                Some(t)
            }
            _ => None,
        }
    }

    /// Whether this is "when you cast this spell" (rule 113.6k), alone or
    /// as one of its trigger events ("when you cast this spell and
    /// whenever this creature attacks": that part works on the stack).
    pub(crate) fn is_cast_this_spell(&self) -> bool {
        match self {
            Trigger::While { trigger, .. } => trigger.is_cast_this_spell(),
            Trigger::AnyOf(triggers) => triggers.iter().any(Trigger::is_cast_this_spell),
            Trigger::On(f) => {
                f.kind == EventKind::SpellCast && f.object_filter().is_some_and(|o| o.is_itself())
            }
            _ => false,
        }
    }
}

/// What "whenever [these] are tapped for [type of] mana while [conditions]"
/// watches for (rule 106.12a).
pub(crate) struct TappedForMana<'a> {
    pub what: &'a ObjectFilter,
    pub mana: Option<ManaType>,
    pub during: Vec<&'a Condition>,
    /// It watches for any ability of theirs that has its controller add
    /// mana, instead of for tapping them for mana.
    pub by_any_ability: bool,
}

/// Whose spells and abilities `StaticAbility::CantCauseYouTo` is about.
#[derive(
    Copy,
    Clone,
    Debug,
    Default,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum Causes {
    /// "Spells and abilities your opponents control".
    #[default]
    OpponentsSpellsAndAbilities,
    /// "Triggered abilities you control" (rule 603), delayed and reflexive
    /// ones included.
    YourTriggeredAbilities,
}

/// What `StaticAbility::CantCauseYouTo` forbids.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum CausedAction {
    Discard,
    Sacrifice,
    Exile,
}

/// `TriggersAdditionalTime::cause`, or the `entering` flag it replaced (in
/// saved states): `true` is "a permanent entering the battlefield".
#[derive(Deserialize)]
#[serde(untagged)]
enum CauseOrEntering {
    Entering(bool),
    Cause(Option<EventFilter>),
}

pub(super) fn cause_or_entering<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<EventFilter>, D::Error> {
    Ok(match CauseOrEntering::deserialize(d)? {
        CauseOrEntering::Entering(true) => Some(EventFilter::enters(ObjectFilter::permanent())),
        CauseOrEntering::Entering(false) => None,
        CauseOrEntering::Cause(cause) => cause,
    })
}
