//! Events (rule 700.1: anything that happens in a game is an event), the
//! game's record of them, and the patterns that pick them out.
//!
//! Rules embodied here: 700.1: every event is recorded as it happens
//! ([`GameEvent`], in [`History`]); 603.2: a triggered ability's trigger
//! event is a pattern matched against each event ([`EventFilter`], used by
//! `Trigger::On`); 603.10 / 603.10a: abilities and conditions that look
//! back in time see an object as it last existed ([`LastKnown`]); 400.7:
//! an object that changes zones is a new object, so an event names the
//! object it became; 113.7a / 608.2h: last known information.
//!
//! Card texts about what happened ("if a creature died this turn", "the
//! number of cards you've drawn this turn", "whenever you sacrifice a
//! permanent") are compositions: an [`EventFilter`] (the kind of event plus
//! [`EventPredicate`]s), queried with `Condition::Happened` /
//! `Amount::CountEvents` / `Amount::SumEvents` over a [`Window`], or
//! triggered on with `Trigger::On`.

use crate::ability::Who;
use crate::card::CardDefinition;
use crate::effect::PlayerRef;
use crate::ids::{ObjectId, PlayerId};
use crate::object::CounterKind;
use crate::target::{FilterZone, ObjectFilter};
use crate::turn::Step;
use crate::zone::Zone;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// An object as it last existed before an event moved it or used it up
/// (rules 603.10a, 113.7a, 608.2h), or a spell as it was cast (601.2i).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct LastKnown {
    /// Its characteristics then, with continuous effects applied (613);
    /// saved by reference when they're the printed card's
    /// (`crate::saved_cards`).
    #[serde(with = "crate::saved_cards::card")]
    #[schemars(with = "crate::saved_cards::SavedCard")]
    pub card: Arc<CardDefinition>,
    pub controller: PlayerId,
    pub token: bool,
    /// Rule 108.3: its owner ("a card you own left your graveyard"),
    /// which never changes, kept for when the object is gone. `None` in
    /// states saved before it was recorded, and where nothing asks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<PlayerId>,
    /// A copy of a card, cast (rule 707.12), or of a spell (707.10): not a
    /// card (108.2).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub copy: bool,
}

impl LastKnown {
    pub fn new(card: Arc<CardDefinition>, controller: PlayerId, token: bool) -> LastKnown {
        LastKnown {
            card,
            controller,
            token,
            owner: None,
            copy: false,
        }
    }

    /// Whether it was a copy of a card or a spell.
    pub fn being_copy(mut self, copy: bool) -> LastKnown {
        self.copy = copy;
        self
    }

    /// Owned by `owner` (rule 108.3).
    pub fn owned_by(mut self, owner: PlayerId) -> LastKnown {
        self.owner = Some(owner);
        self
    }
}

/// Something that happened (rule 700.1), recorded in [`History`] as it
/// happens. Objects are named by the id they have after the event (rule
/// 400.7: a moved object is a new object).
///
/// What a `Trigger::On` ability sees of the event (`Objects::Triggering`,
/// `PlayerRef::Triggering`, `Objects::TriggeringOther` and
/// `Amount::EventAmount`) is listed with each kind.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub enum GameEvent {
    /// Rule 400.7: `object` (the new object) was put into `to` from
    /// `from`; `player` controlled it before. Moving onto the battlefield
    /// is a zone change from the zone it left (as the move happens; the
    /// permanent's own abilities don't see it, rule 603.10a) and, once the
    /// entry is complete, [`GameEvent::Entered`] (603.6a).
    /// `last_known`: how it last existed in the zone it left (its
    /// characteristics, controller, token-ness and owner), recorded for
    /// every move (`engine::zones`, the one place objects move): the
    /// events that look back in time are judged by it (rules 603.6c,
    /// 603.10a: "dies", "leaves the battlefield", "leaves your graveyard",
    /// [`GameEvent::looks_back`]), and any of them once the object has
    /// moved on again (rule 608.2h). `None` for the second card of a
    /// melded permanent and in states saved before it was recorded for
    /// moves other than from the battlefield. Rides along: the object and
    /// the player.
    ZoneChange {
        object: ObjectId,
        from: Zone,
        to: Zone,
        player: PlayerId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        last_known: Option<Arc<LastKnown>>,
        /// Rule 603.2: the controller of the spell or ability that caused
        /// the move ("a spell or ability an opponent controls causes a land
        /// to be put into your graveyard"); `None` for a move no spell or
        /// ability caused (a cost, a state-based action, a game rule).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cause: Option<PlayerId>,
        /// Rule 702.167a: the player who was activating a craft ability as
        /// it moved (paying its costs, 602.2: "exiled ... while you're
        /// activating a craft ability"); `None` otherwise.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        crafting: Option<PlayerId>,
        /// Rules 713.8 / 713.8e: the second of the two cards a melded
        /// permanent became as it left the battlefield: a card put into
        /// `to`, not a permanent leaving the battlefield (that is the event
        /// for the first card, with `last_known`), so only what doesn't ask
        /// where it came from ("put into a graveyard from anywhere") sees
        /// it.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        melded_card: bool,
        /// Rule 608.2n: a spell put into this zone from the stack as it
        /// finished resolving ("when this spell is put into a graveyard
        /// during its resolution", 702.55a; `EventPredicate::Resolved`),
        /// not one countered or otherwise removed from the stack.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        resolved: bool,
        /// Rule 701.21a: a permanent put into its owner's graveyard by
        /// being sacrificed (`EventPredicate::BySacrifice`).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        sacrificed: bool,
        /// Rule 701.25a: a card put into its owner's graveyard as they
        /// surveilled (`EventPredicate::BySurveil`), not milled.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        surveilled: bool,
    },
    /// Rule 603.6a: a permanent entered the battlefield, from the zone
    /// `from` (`None` for a token created there, the stack for one a copy
    /// of a permanent spell became, 111.13); `face_down`: it entered
    /// face down (rules 708.3, 701.40a: whether it's face down later
    /// doesn't change that). Rides along: the permanent.
    Entered {
        object: ObjectId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        from: Option<Zone>,
        /// Rules 302.2 / 116.2a / 608.2c: the player who put it onto the
        /// battlefield; `None` for a token (created there, 111.1).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        put_by: Option<PlayerId>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        face_down: bool,
        /// Rule 603.10: the permanent as it entered (characteristics and
        /// controller), for looking back at it later in the turn ("if a
        /// Frog entered under your control this turn"), whatever happened
        /// to it since. `None` in saves from before it was recorded.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        as_entered: Option<Arc<LastKnown>>,
        /// Rule 110.2: the player it entered the battlefield under the
        /// control of ("entered the battlefield under your control this
        /// turn", `EventPredicate::Player`), whoever controls it later.
        /// `None` in states saved before this was recorded.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        controller: Option<PlayerId>,
    },
    /// Rule 701.21: `player` sacrificed a permanent, now `object` in its
    /// new zone, which `last_known` describes as it last existed (603.10a).
    /// Rides along: the object and the player.
    Sacrificed {
        object: ObjectId,
        player: PlayerId,
        last_known: Arc<LastKnown>,
        /// Rule 702.119c: the alternative cost of the spell being cast
        /// that this sacrifice paid ("when you sacrifice this creature
        /// while casting a spell with emerge",
        /// `EventPredicate::AlternativeCostPaid`); `None` otherwise.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        paying_for: Option<crate::action::AlternativeCost>,
    },
    /// Rule 701.8a: a permanent `player` controlled was destroyed (by an
    /// effect or, 701.8b, a state-based action), now `object` in its new
    /// zone, which needn't be a graveyard (614.6: a replacement effect may
    /// put it elsewhere, it was still destroyed); `last_known` describes it
    /// as it last existed (603.10a). "Destroyed this way". `cause`: the
    /// controller of the spell or ability that destroyed it (rule 603.2:
    /// "destroyed by a spell or ability an opponent controlled"), `None`
    /// for a state-based action (701.8b). Rides along: the object and the
    /// player.
    Destroyed {
        object: ObjectId,
        player: PlayerId,
        last_known: Arc<LastKnown>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cause: Option<PlayerId>,
    },
    /// Rule 701.9: `player` discarded a card, now `card` in its new zone;
    /// `cause`: the controller of the spell or ability that made them
    /// (rules 701.9a, 603.2), `None` for a cost or a game rule. Rides
    /// along: the card and the player.
    Discarded {
        player: PlayerId,
        card: ObjectId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cause: Option<PlayerId>,
    },
    /// Rule 702.29c: `player` cycled a card, now `card` in its new zone,
    /// paying `x` for an X in the cycling cost (107.3e: "when you cycle
    /// this card" uses it). Rides along: the player.
    Cycled {
        player: PlayerId,
        card: ObjectId,
        #[serde(default)]
        x: u32,
    },
    /// Rule 701.17a: `player` milled a card, now `card` where it went
    /// (701.17c). One for each card milled, fired once all the cards milled
    /// at the same time have moved (every player's), so an ability of one of
    /// them sees the others, and "one or more" gathers them (603.2c). Rides
    /// along: the card and the player.
    Milled { player: PlayerId, card: ObjectId },
    /// Rule 601.2i: `caster` cast `spell`, which `cast` describes as it was
    /// cast, from the zone `from` (601.2a: the card moved from there to the
    /// stack), paying `alternative` rather than its mana cost if an
    /// alternative cost was paid (118.9; 702.185c: "a spell was warped").
    /// Rides along: the spell and the caster.
    SpellCast {
        spell: ObjectId,
        caster: PlayerId,
        cast: Arc<LastKnown>,
        from: Zone,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        alternative: Option<crate::action::AlternativeCost>,
        /// Rule 118.9: the permanent whose static ability allowed the
        /// alternative cost paid (`AlternativeCost::Allowed`), for "once
        /// each turn".
        #[serde(default, skip_serializing_if = "Option::is_none")]
        allowed_by: Option<ObjectId>,
        /// Rule 601.3: the object whose static ability ("you may play
        /// [cards] from [zone]", `StaticAbility::MayPlay`) is what let it be
        /// cast from there (`EventPredicate::PlayedBySourcesPermission`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        permitted_by: Option<ObjectId>,
        /// Rules 601.2h / 700.14: the mana spent to pay its total cost (the
        /// event's amount; life, tapped creatures and exiled cards aren't
        /// mana).
        #[serde(default)]
        mana_spent: u32,
    },
    /// Rules 701.6 / 603.10e: a spell or ability `by` controlled countered
    /// `spell`, judged as it last was on the stack. Rides along: the spell
    /// and the player.
    SpellCountered { spell: ObjectId, by: PlayerId },
    /// Rules 707.10 / 707.10c: `controller` put `spell`, a copy of a
    /// spell, onto the stack (copying a spell isn't casting it; "whenever
    /// you cast or copy", 207.2c magecraft). Rides along: the copy and its
    /// controller.
    SpellCopied {
        spell: ObjectId,
        controller: PlayerId,
        /// The spell it's a copy of ("whenever you copy a spell, [...] copy
        /// that spell"), the related object (`Objects::TriggeringOther`): as
        /// it last existed on the stack once it has left it (608.2h).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        original: Option<ObjectId>,
    },
    /// Rules 115.1 / 702.21a: `object` became the target of the spell or
    /// ability `by`, which `player` controls. Rides along: the spell or
    /// ability and its controller.
    Targeted {
        object: ObjectId,
        by: ObjectId,
        player: PlayerId,
        /// `by` is an activated or triggered ability, not a spell (rule
        /// 113.1c).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        by_ability: bool,
        /// Rule 702.165a: `by` is a backup ability (or a copy of one).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        by_backup: bool,
        /// Rule 602.1: `by` is an activated ability, or a copy of one
        /// (`EventPredicate::TargetedByActivatedAbility`).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        by_activated: bool,
        /// The player who controlled the object as it became the target,
        /// if it was a creature on the battlefield then, whatever it has
        /// become since (`EventPredicate::TargetedCreatureOf`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        creature_of: Option<PlayerId>,
        /// Rule 113.7a: when `by` is an ability, the object it came from
        /// (`EventPredicate::AbilitySource`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ability_source: Option<ObjectId>,
    },
    /// Rules 115.1 / 601.2c / 115.7: `player` chose one or more targets for
    /// the spell or ability `by`: as it was put on the stack, or by changing
    /// one or more of its targets, or a copy's (707.10c), as the ability or
    /// spell of `changed_by` resolved. One event however many were chosen;
    /// none for targets chosen at random. Rides along: the spell or ability
    /// and the player.
    TargetsChosen {
        by: ObjectId,
        player: PlayerId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        changed_by: Option<ObjectId>,
    },
    /// Rules 601.2a / 602.2a / 603.3 / 707.10: the spell or ability
    /// `entry`, controlled by `player`, was put onto the stack (cast,
    /// activated, triggered or a copy) with a single target (115.7b).
    /// Rides along: the spell or ability and the player.
    PutOnStackWithOneTarget { entry: ObjectId, player: PlayerId },
    /// Rule 115.1: the player `target` became the target of the spell or
    /// ability `by`, which `player` controls (an event of kind `Targeted`:
    /// "whenever a player or permanent becomes the target of ..."). Rides
    /// along: the spell or ability and its controller.
    PlayerTargeted {
        target: PlayerId,
        by: ObjectId,
        player: PlayerId,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        by_ability: bool,
        /// Rule 602.1: `by` is an activated ability, or a copy of one.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        by_activated: bool,
        /// Rule 113.7a: when `by` is an ability, the object it came from
        /// (`EventPredicate::AbilitySource`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ability_source: Option<ObjectId>,
    },
    /// Rules 602.2b / 606.2: `player` activated an ability of `source`;
    /// `loyalty`: a loyalty ability, paid by removing `loyalty_removed`
    /// loyalty counters (606.4). A mana ability's activation is one too
    /// (`mana_ability`), which a filter matches only with
    /// `EventPredicate::IncludingManaAbilities`. Rides along: the player;
    /// the amount is `loyalty_removed`.
    AbilityActivated {
        player: PlayerId,
        source: ObjectId,
        loyalty: bool,
        loyalty_removed: u32,
        /// Rule 702.6a: it was an equip ability ("the first equip ability
        /// you activate each turn").
        #[serde(default)]
        equip: bool,
        /// Rule 602.2a: the ability on the stack (its `ability_id`), the
        /// related object ("copy that ability": `Objects::TriggeringOther`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ability: Option<ObjectId>,
        /// Which of its source's abilities it is (its index among them),
        /// for "if this ability has been activated N or more times this
        /// turn" (`EventPredicate::ThisAbility`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        index: Option<usize>,
        /// Which one, whatever others the source gains or loses.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        identity: Option<crate::object::AbilityIdentity>,
        /// The keyword whose ability it was (rules 702.177a exhaust,
        /// 702.193a power-up, 702.49a ninjutsu), if any. Saved before
        /// power-up and ninjutsu were recorded, an exhaust ability was
        /// `"exhaust": true`, which still loads.
        #[serde(
            default,
            alias = "exhaust",
            deserialize_with = "keyword_or_saved_exhaust_flag",
            skip_serializing_if = "Option::is_none"
        )]
        keyword: Option<crate::ability::ActivatedKeyword>,
        /// Rules 605.1a / 605.3a: it was a mana ability (activated, and
        /// resolved at once, without the stack).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        mana_ability: bool,
        /// Rules 602.2b / 601.2h: how much mana was spent to activate it
        /// (`EventPredicate::ManaSpentAtLeast`). States saved before it was
        /// recorded read 0.
        #[serde(default, skip_serializing_if = "is_zero")]
        mana_spent: u32,
        /// Rules 602.1a / 107.5: {T} was in its activation cost.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        tap_cost: bool,
        /// Rule 602.1: the zone its source was in as it was activated,
        /// before its costs moved it ("activated an ability of a card in a
        /// graveyard", `EventPredicate::From`). `None` in states saved
        /// before this was recorded.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        from: Option<Zone>,
        /// Rules 602.1a / 107.3: {X} was in its activation cost.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        x_in_cost: bool,
        /// Rules 602.2b / 701.21a: how many permanents were sacrificed to
        /// pay its costs. One sacrificed for mana that paid them wasn't: that
        /// paid for the mana ability (605.3a).
        #[serde(default, skip_serializing_if = "is_zero")]
        sacrificed: u32,
        /// Rules 602.2b / 119.4: the life paid for its costs, for its
        /// Phyrexian mana symbols too (107.4f).
        #[serde(default, skip_serializing_if = "is_zero")]
        life_paid: u32,
        /// Rules 602.2b / 106.3: where the mana that paid its costs came
        /// from.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        mana_spent_sources: Vec<crate::object::ManaSpentFrom>,
    },
    /// Rule 608.2p: a mana ability of `source` resolved, producing `amount`
    /// mana. Rides along: the source; the amount.
    ManaAbilityResolved {
        source: ObjectId,
        amount: i32,
        /// Which of its source's abilities it is (`EventPredicate::ThisAbility`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        index: Option<usize>,
        /// Which one, whatever others the source gains or loses.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        identity: Option<crate::object::AbilityIdentity>,
    },
    /// Rule 122.6: `by` put `count` counters of a kind on `object`
    /// (122.6a), which then had `total` of them. Rides along: the object;
    /// the amount is `count`.
    CountersPut {
        object: ObjectId,
        counter: CounterKind,
        count: u32,
        by: PlayerId,
        total: u32,
        /// Rule 122.6: the player who controlled the permanent as the
        /// counters were put on it ("a counter was put on a permanent
        /// under your control this turn", `EventPredicate::ControlledThen`),
        /// whoever controls it later. `None` in states saved before this
        /// was recorded.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        controller: Option<PlayerId>,
    },
    /// Rules 122.6 / 122.1f: `by` put `count` counters of a kind on the
    /// player `player` (an event of kind `CountersPut`: "whenever you put
    /// one or more counters on a permanent or player"), who then had
    /// `total` of them. The event is about `by`, like `CountersPut`.
    /// Rides along: the player who got them; the amount is `count`.
    PlayerCountersPut {
        player: PlayerId,
        counter: CounterKind,
        count: u32,
        by: PlayerId,
        total: u32,
    },
    /// Rule 122.1: `count` counters of a kind were removed from `object`,
    /// leaving `remaining`. Rides along: the object; the amount is `count`.
    CountersRemoved {
        object: ObjectId,
        counter: CounterKind,
        count: u32,
        remaining: u32,
        /// Rules 122.1 / 603.2: the player who removed them — the one who
        /// paid a cost removing them, or the controller of the spell or
        /// ability whose effect removed them ("when you remove the last
        /// counter", the event's player). `None` when a game rule removed
        /// them (a state-based action, damage to a planeswalker or
        /// battle, a shield counter's replacement), and in states saved
        /// before this was recorded.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        by: Option<PlayerId>,
    },
    /// Rules 122.1 / 107.14: `count` counters of a kind were removed from
    /// the player `player` (an event of kind `CountersRemoved`), who had
    /// `remaining` left: they paid {E}, or an effect had them lose
    /// counters. The event is about `by`, like `CountersRemoved`. Rides
    /// along: the player who had them; the amount is `count`.
    PlayerCountersRemoved {
        player: PlayerId,
        counter: CounterKind,
        count: u32,
        remaining: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        by: Option<PlayerId>,
    },
    /// Rule 701.26a: a permanent became tapped; `paid_for` when it was
    /// tapped to pay a teamwork cost (702.194a), or as it crewed a Vehicle
    /// (702.122b) or saddled a permanent (702.171c), `cost_of` being that
    /// Vehicle or Mount (or the spell, or the object whose ability, a "tap an
    /// untapped ..." cost it paid). Rides along: it, then (`related`) the Vehicle or
    /// Mount. Saved before crew and saddle were recorded, a teamwork tap
    /// was `"for_teamwork": true`, which still loads.
    Tapped {
        object: ObjectId,
        #[serde(
            default,
            alias = "for_teamwork",
            deserialize_with = "paid_for_or_saved_teamwork_flag",
            skip_serializing_if = "Option::is_none"
        )]
        paid_for: Option<crate::ability::TapCost>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cost_of: Option<ObjectId>,
        /// Rules 701.26a / 603.2: the player who tapped it ("whenever you
        /// tap an untapped creature an opponent controls"): the controller
        /// of the spell or ability whose effect tapped it; otherwise (a
        /// cost, attacking 508.1f, regenerating 701.19a) its controller.
        /// `None` in states saved before this was recorded.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cause: Option<PlayerId>,
        /// Rule 508.1f: it became tapped as it was declared an attacker
        /// ("if it isn't being declared as an attacker").
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        attacking: bool,
        /// Rules 608.2h / 702.122c: the permanent as it was tapped to pay a
        /// `paid_for` cost, which looking back later judges it by ("if an
        /// Assassin crewed it this turn"). `None` for any other tapping,
        /// and in states saved before this was recorded.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        as_tapped: Option<Arc<LastKnown>>,
    },
    /// Rule 701.26b: a permanent became untapped. Rides along: it.
    Untapped { object: ObjectId },
    /// Rule 702.26b: a permanent phases out, directly or indirectly. It's
    /// fired just before its status changes, for every permanent phasing
    /// out at the same time, so that what triggers on it looks back in time
    /// (603.10b). It's no zone change (702.26d). Rides along: it.
    PhasedOut { object: ObjectId },
    /// Rule 702.26c: a permanent phased in, once everything that phases in
    /// and out at the same time has. Rides along: it.
    PhasedIn { object: ObjectId },
    /// Rules 500.1 / 502.3: `object` was an untapped permanent, controlled
    /// by `controller`, as the turn began (before its untap step): "if
    /// it started the turn untapped", "the untapped lands they controlled
    /// at the beginning of this turn" (608.2h: judged now as it is or last
    /// existed). Recorded for each such permanent as the turn begins;
    /// nothing triggers on it. The event is about `controller`. Rides
    /// along: the object.
    UntappedAsTurnBegan {
        object: ObjectId,
        controller: PlayerId,
    },
    /// Rule 702.122: a Vehicle became crewed (702.122e: "whenever [this]
    /// becomes crewed" triggers on it). Rides along: it; the amount is
    /// `by`, how many creatures were tapped to pay the crew cost of the
    /// ability that made it so ("if it was crewed by exactly two
    /// creatures", 702.122c). States saved before it was recorded read 0.
    Crewed {
        object: ObjectId,
        #[serde(default, skip_serializing_if = "is_zero")]
        by: u32,
    },
    /// Rules 508.1a-c: a creature that could have been declared as an attacker
    /// wasn't, as the active player declared attackers. Rides along: it.
    DidntAttack { object: ObjectId },
    /// Rule 702.154c: `attacker` enlisted `enlisted`: `player`, its
    /// controller, paid the cost of its enlist ability by tapping
    /// `enlisted` as it attacked. Rides along: the attacker, then
    /// (`related`) the enlisted creature.
    Enlisted {
        player: PlayerId,
        attacker: ObjectId,
        enlisted: ObjectId,
    },
    /// Rule 701.43a: `player` exerted `permanent` (to pay a cost,
    /// `Cost::ExertThis`, or, `as_it_attacks`, as the optional cost to
    /// attack of "you may exert this creature as it attacks", 701.43d), for
    /// "whenever you exert a creature" and the linked "when you do"
    /// (607.2h). Rides along: the permanent.
    Exerted {
        player: PlayerId,
        permanent: ObjectId,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        as_it_attacks: bool,
    },
    /// Rules 701.19a-b: a permanent regenerated: its destruction was
    /// replaced (not: a shield was created). Rides along: it.
    Regenerated { object: ObjectId },
    /// Rule 702.171b: a permanent became saddled ("whenever [it] becomes
    /// saddled"). Rides along: it.
    BecameSaddled { object: ObjectId },
    /// Rules 702.170a / 702.170c: a card in exile became plotted (by the
    /// plot special action or an effect); `player` is its owner, who may
    /// cast it on a later turn (702.170d). Rides along: the card and the
    /// player.
    BecamePlotted { object: ObjectId, player: PlayerId },
    /// Rules 701.3a / 603.2e: the Aura, Equipment or Fortification
    /// `attachment` became attached to the permanent `object` (by an effect,
    /// or entering attached). The permanent is what the event is about;
    /// the attachment is its source (`EventPredicate::Source`: "whenever
    /// an Aura becomes attached to this creature"). Rides along: the
    /// permanent, then (`related`) the attachment.
    BecameAttached {
        object: ObjectId,
        attachment: ObjectId,
    },
    /// Rule 702.112a: a permanent became renowned. Rides along: it.
    BecameRenowned { object: ObjectId },
    /// Rules 715.2 / 715.2d: the final chapter ability of the Saga `object`
    /// (as it is, or last existed) has resolved, its instructions followed
    /// and itself off the stack. Rides along: the Saga.
    FinalChapterResolved { object: ObjectId },
    /// Rules 701.14a-c: `object` fought `other` ("whenever a creature you
    /// control fights"): one event for each of the two creatures (one, for
    /// a creature that fights itself), fired even when no damage is dealt
    /// (701.14b: only a creature that left the battlefield or stopped being
    /// a creature doesn't fight). Rides along: `object`.
    Fought { object: ObjectId, other: ObjectId },
    /// Rule 701.37a: a permanent became monstrous; `n` is the N of the
    /// monstrosity that made it so (the event amount: 701.37c's X).
    /// Rides along: it.
    BecameMonstrous { object: ObjectId, n: u32 },
    /// Rule 701.54d: the Ring tempted `player` (once each time, even if they
    /// chose nobody); `bearer` is the creature they chose as their
    /// Ring-bearer (701.54a), again if it already was. Rides along: it and
    /// the player.
    RingTempted {
        player: PlayerId,
        bearer: Option<ObjectId>,
    },
    /// Rule 701.38: the players finished voting: every vote cast, the secret
    /// ones revealed. Rides along: the votes (`Amount::Votes`,
    /// `PlayerRef::OpponentsVoting`).
    PlayersFinishedVoting {
        votes: Vec<crate::mechanics::vote::Vote>,
    },
    /// Rule 720.3a: `object` (a Case) became solved; `player` controlled it
    /// ("whenever you solve a Case"). Rides along: the permanent and the
    /// player.
    BecameSolved { object: ObjectId, player: PlayerId },
    /// Rule 702.143a: `player` foretold `card` (the card now face down in
    /// exile).
    Foretold { player: PlayerId, card: ObjectId },
    /// Rules 120.1 / 120.3: `source` dealt `amount` damage to a player or
    /// to a permanent (`object`); `combat`: combat damage (120.2a);
    /// `excess`: some of it was excess damage (120.10). Rides along: the
    /// permanent if the filter asks about it, else the source; the player;
    /// the amount.
    DamageDealt {
        source: ObjectId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        player: Option<PlayerId>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        object: Option<ObjectId>,
        amount: i32,
        combat: bool,
        #[serde(default)]
        excess: bool,
        /// Rules 120.4a / 120.10: how much of it was excess damage ("damage
        /// equal to the excess", `Amount::EventExcessDamage`); 0 in saves
        /// from before it was recorded.
        #[serde(default, skip_serializing_if = "crate::event::is_zero_i32")]
        excess_amount: i32,
        /// Rule 702.15b: the player the source's lifelink makes gain that
        /// much life (its controller), gained once for all the source
        /// dealt at the same time (702.15e, with the `SourceDealtDamage`
        /// event).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        lifelink: Option<PlayerId>,
        /// Rules 108.4 / 110.2: who controlled the source as it dealt the
        /// damage ("sources you controlled dealt damage this turn",
        /// `EventPredicate::SourceControlledThen`); `None` in saves from
        /// before it was recorded.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        source_controller: Option<PlayerId>,
        /// Rule 110.2: who controlled the permanent dealt the damage
        /// (`object`) as it was dealt ("a creature an opponent controlled
        /// was dealt excess damage this turn", `EventPredicate::
        /// ControlledThen`); `None` for damage to a player, and in saves
        /// from before it was recorded.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        object_controller: Option<PlayerId>,
        /// Rules 700.1 / 603.10: the source as it dealt the damage (its
        /// characteristics then), which looking back judges it by ("red
        /// sources you controlled dealt damage this turn", whatever it is
        /// now); `None` in saves from before it was recorded.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        source_as_dealt: Option<Arc<LastKnown>>,
        /// Rules 120.3a / 603.2c: the life the player lost from this damage;
        /// the damage dealt at the same time makes them lose life once, in
        /// all (one `LifeLost` event per player, fired after the damage
        /// events). 0 in saves from before it was recorded.
        #[serde(default, skip_serializing_if = "is_zero_i32")]
        life_lost: i32,
    },
    /// Rules 120.4d / 510.2 / 603.2c: `source` dealt `amount` damage in all
    /// to the recipients it dealt damage to at the same time (one damage
    /// instruction, or one combat damage step), fired once for each source
    /// after its `DamageDealt` events: "whenever [this] deals N or more
    /// damage" triggers once, on the total. Rides along: the source; the
    /// amount.
    SourceDealtDamage {
        source: ObjectId,
        amount: i32,
        combat: bool,
        /// Rules 120.4d / 510.2: how much each permanent and player was
        /// dealt, in the order it dealt the damage
        /// (`EventPredicate::DealtExactly`). Empty in states saved before
        /// this was recorded.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        to: Vec<(crate::target::Target, i32)>,
    },
    /// Rules 120.4d / 510.2 / 603.2c: a player or a permanent (`object`)
    /// was dealt `amount` damage in all at the same time (one damage
    /// instruction, or one combat damage step), by one or more sources;
    /// fired once for each recipient after the `DamageDealt` events:
    /// "whenever [this] is dealt damage" triggers once, on the total.
    /// Rides along: the permanent; the player; the amount.
    RecipientDealtDamage {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        player: Option<PlayerId>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        object: Option<ObjectId>,
        amount: i32,
        combat: bool,
        /// Rule 120.10: how much of it was excess damage, its sources
        /// counted together; 0 in saves from before it was recorded.
        #[serde(default, skip_serializing_if = "crate::event::is_zero_i32")]
        excess_amount: i32,
        /// Rules 510.2 / 603.2c: the sources that dealt it the damage, in
        /// the order they did (`EventPredicate::Source` matches if any of
        /// them does: "whenever one or more Dragons you control deal combat
        /// damage to a player"); a trigger's `Objects::LastMoved` is those
        /// matching its source filter ("one of those Dragons"). Empty in
        /// states saved before this was recorded.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        sources: Vec<ObjectId>,
    },
    /// Rule 615.13: `amount` damage that would have been dealt to `player`
    /// was prevented. Rides along: the player; the amount.
    DamagePrevented { player: PlayerId, amount: i32 },
    /// Rules 615.5 / 615.7: a prevention shield a resolved spell or ability
    /// created prevented `amount` damage; `origin` is that spell or ability's
    /// source as it resolved (the event's source), so "for each 1 damage
    /// prevented this way" sums these for it. `source`, what would have dealt
    /// the damage, is the event's object ("whenever damage from a [quality]
    /// source is prevented this way").
    ShieldPrevented {
        origin: ObjectId,
        amount: i32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        source: Option<ObjectId>,
    },
    /// Rule 119.9: `player` gained `amount` life. Rides along: the player;
    /// the amount.
    LifeGained {
        player: PlayerId,
        amount: i32,
        /// Rule 119.9: what caused the gain ("whenever a white instant or
        /// sorcery spell causes you to gain life"): the spell or ability
        /// whose instruction gained it (its source), or the source of
        /// lifelink damage (120.3f, 702.15b); `None` when saved before this
        /// was recorded, or for no source.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        source: Option<ObjectId>,
    },
    /// Rule 119.3: `player` lost `amount` life. Rides along: the player;
    /// the amount.
    LifeLost {
        player: PlayerId,
        amount: i32,
        /// Rule 119.4: the life was paid (a cost, or a payment an effect
        /// asks for): "whenever you pay life".
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        paid: bool,
        /// Rule 119.3: the controller of the spell or ability whose
        /// instruction caused the loss (`EventPredicate::CauseControlledBy`:
        /// "whenever a spell or ability you control causes you to lose
        /// life"); `None` for life lost to damage (120.3a) or radiation, for
        /// life paid (119.4), and in states saved before this was recorded.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cause: Option<PlayerId>,
    },
    /// Rules 510.2 / 603.2c: a combat damage step's damage was dealt, these
    /// players among the recipients.
    PlayersDealtCombatDamage { players: Vec<PlayerId> },
    /// Rule 121.1: `player` drew a card (`card`, in their hand). Rides
    /// along: the player.
    Drew {
        player: PlayerId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        card: Option<ObjectId>,
    },
    /// Rule 603.11: `source`'s "reveal the first card you draw each turn"
    /// revealed `card` as `player` drew it. Rides along: the card and the
    /// player.
    RevealedAsDrawn {
        source: ObjectId,
        player: PlayerId,
        card: ObjectId,
    },
    /// Rule 701.24a: `player` shuffled their library. Rides along: the
    /// player. `cause` controls the spell or ability that caused it (none
    /// for the shuffles that start a game, 103.3).
    Shuffled {
        player: PlayerId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cause: Option<PlayerId>,
    },
    /// Rule 701.22d: `player` finished scrying. Rides along: the player;
    /// the amount is `looked`, the number of cards they looked at
    /// (701.22a: fewer than the scry's number when the library had fewer;
    /// "for each card looked at while scrying this way"). States saved
    /// before it was recorded read 0.
    Scried {
        player: PlayerId,
        #[serde(default, skip_serializing_if = "is_zero")]
        looked: u32,
    },
    /// Rule 701.22a: `player` put `count` cards, one or more, on the bottom
    /// of their library while scrying. Rides along: the player; the amount
    /// is `count` ("that many").
    ScriedToBottom { player: PlayerId, count: u32 },
    /// Rule 701.25d: `player` finished surveilling. Rides along: the player.
    Surveilled { player: PlayerId },
    /// Rule 701.34a: `player` proliferated (once per proliferate, even
    /// when they chose nothing or nothing had a counter). Rides along: the
    /// player.
    Proliferated { player: PlayerId },
    /// Rule 603.2b: a step began, `player` the active player. Rides along:
    /// the player.
    StepBegan { step: Step, player: PlayerId },
    /// Rule 508.1: `player` declared these attackers (never none). Rides
    /// along: the attacker the filter asks about, if it does, and the
    /// attacking player; the amount is the number of attackers.
    Attacked {
        player: PlayerId,
        attackers: Vec<ObjectId>,
        /// Rule 508.1b: what each attacker (in the same order) was declared
        /// attacking; empty in states saved before this was recorded.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        targets: Vec<crate::object::AttackTarget>,
        /// Rule 506.2: each attacker's defending player as it was declared
        /// (in the same order): the player it attacks, the controller of
        /// the planeswalker it attacks, or the battle's protector. Empty in
        /// states saved before this was recorded.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        defenders: Vec<PlayerId>,
        /// Rules 508.1 / 603.10: each attacker (in the same order) as it
        /// was declared, for looking back at the attack ("if you attacked
        /// with a Rogue this turn"). Empty in states saved before this was
        /// recorded.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        as_declared: Vec<LastKnown>,
        /// Rule 508.1d: those of the attackers a requirement to attack
        /// applied to as they were declared ("if that creature had to
        /// attack this combat", `EventPredicate::HadToAttack`). Empty in
        /// states saved before this was recorded.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        had_to_attack: Vec<ObjectId>,
    },
    /// Rule 509.1i: creatures became blocking creatures, each `(blocker,
    /// attacker)` pair once. `declared`: they were declared as blockers
    /// (509.1), not put onto the battlefield blocking (509.4).
    /// `newly_blocked`: attackers that were unblocked until now.
    Blocks {
        blocks: Vec<(ObjectId, ObjectId)>,
        declared: bool,
        newly_blocked: Vec<ObjectId>,
        /// Rules 509.1g-h / 603.10: each creature of `blocks`, once, as it
        /// was then, for looking back at the block ("blocked or was blocked
        /// by a legendary creature this turn"). Empty in states saved before
        /// this was recorded.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        as_it_was: Vec<(ObjectId, LastKnown)>,
    },
    /// Rules 508.3f / 509.3g: blockers were declared and these attacking
    /// creatures weren't blocked.
    Unblocked { attackers: Vec<ObjectId> },
    /// Rule 305.1: `player` played a land, now `land` on the battlefield,
    /// from the zone `from` (their hand, or another zone an effect let them
    /// play it from). Rides along: the land and the player.
    LandPlayed {
        player: PlayerId,
        land: ObjectId,
        from: Zone,
        /// The object whose static ability is what let it be played from
        /// there (`SpellCast::permitted_by`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        permitted_by: Option<ObjectId>,
    },
    /// `player` bent an element (rules 701.65b airbend, 701.66b earthbend,
    /// 701.67c waterbend, 702.189b firebending), for "whenever you
    /// [bend]" and "if you've [bent] this turn". Rides along: the player.
    Bent { player: PlayerId, bending: Bending },
    /// Rule 701.50f: `object` connived (the process is complete, even if
    /// some or all of it was impossible), `player` its controller (as it
    /// last existed, 701.50b). Rides along: the object and the player.
    Connived { object: ObjectId, player: PlayerId },
    /// Rule 701.44b: `object` explored (the process is complete, even if
    /// some or all of it was impossible), `player` its controller (as it
    /// last existed, 701.44c). `revealed`: the card revealed, if the library
    /// had one (as the object it was in the library); `land`: it was a land
    /// card (701.44a: "explores a land card"). Rides along: the object and
    /// the player.
    Explored {
        object: ObjectId,
        player: PlayerId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        revealed: Option<ObjectId>,
        #[serde(default)]
        land: bool,
    },
    /// Rule 701.57b: `player` discovered `n` (the process is complete, even
    /// if some or all of it was impossible); `card` the discovered card
    /// (701.57c), as the object it was in exile, if there was one. Rides
    /// along: the card and the player; the amount is N ("discover again
    /// for the same value").
    Discovered {
        player: PlayerId,
        n: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        card: Option<ObjectId>,
    },
    /// Rule 700.11: `player` descended: a permanent card (judged as the card
    /// it is there: not a token, not a copy of a spell) was put into their
    /// graveyard from anywhere, now `card`. "If you descended this turn" and
    /// "the number of times you descended this turn" look back at these,
    /// whether or not the card is still there. Rides along: the card and
    /// the player.
    Descended { player: PlayerId, card: ObjectId },
    /// Rule 701.17a: `player` milled `cards`, all those one instruction put
    /// from the top of their library into their graveyard, as the cards
    /// they are where they went (701.17c): once for each player milling, after
    /// each card's own `Milled`. Rides along: the player.
    FinishedMilling {
        player: PlayerId,
        cards: Vec<ObjectId>,
    },
    /// Rules 701.62a-b: `player` manifested dread (the process is
    /// complete, even if some or all of it was impossible): `manifested`
    /// the permanent manifested, if any, and `milled` the cards they put
    /// into their graveyard this way, as the cards they are there. Rides
    /// along: the first milled card ("a card you put into your graveyard
    /// this way") and the player.
    ManifestedDread {
        player: PlayerId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        manifested: Option<ObjectId>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        milled: Vec<ObjectId>,
    },
    /// Rule 701.27a: a permanent transformed (turned over to its other
    /// face; 712.15: it's the same object). Rule 701.27f: "transforms into
    /// [quality]" asks about it as it is right after. Rides along: it.
    Transformed { object: ObjectId },
    /// Rule 702.140d: this creature mutated: a resolving mutating creature
    /// spell merged with it. Rides along: it.
    Mutated { object: ObjectId },
    /// Rule 732.1a: day became night or night became day (not when it
    /// first became either from neither); `to` is what it is now.
    DayNightChanged {
        to: crate::mechanics::day_night::DayNight,
    },
    /// Rules 708.8 / 702.37e: a face-down permanent was turned face up
    /// (the same object, now with its normal characteristics), by `player`
    /// (the special action's, 116.2b, or the controller of the effect that
    /// turned it, 708.8: "you turned a permanent face up this turn").
    /// Rides along: it.
    TurnedFaceUp {
        object: ObjectId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        player: Option<PlayerId>,
    },
    /// Rules 709.5e-f / 709.5h: the permanent `object` (a Room) was given
    /// the unlocked designation of its `door` half, by `player` (who
    /// unlocked it, or its controller as it entered with the designation,
    /// 709.5d). Rides along: the permanent and the player.
    DoorUnlocked {
        object: ObjectId,
        player: PlayerId,
        door: crate::card::SplitHalf,
    },
    /// Rule 709.5i: the permanent `object` was fully unlocked by `player`:
    /// it got its second unlocked designation (or both at once). Rides
    /// along: the permanent and the player.
    FullyUnlocked { object: ObjectId, player: PlayerId },
    /// Rule 717.2a: `object`'s level became `level` (717.2b). Rides along:
    /// the object; the amount is the level.
    LevelBecame { object: ObjectId, level: u32 },
    /// Rule 702.149c: a resolving training ability put one or more +1/+1
    /// counters on `object` ("whenever this creature trains"). Rides along:
    /// the object.
    Trained { object: ObjectId },
    /// Rule 702.134c: a mentor ability of `mentor` resolved, its target being
    /// `mentored` ("whenever this creature mentors a creature"). Rides along:
    /// the mentor, then (`related`) the creature it mentored.
    Mentored {
        mentor: ObjectId,
        mentored: ObjectId,
    },
    /// Rule 702.30a: the echo cost of `object` was paid ("when this
    /// creature's echo cost is paid").
    EchoPaid { object: ObjectId },
    /// Rule 702.24a: the cumulative upkeep of `object` was paid ("whenever
    /// you pay this enchantment's cumulative upkeep"), spending `mana`.
    CumulativeUpkeepPaid {
        object: ObjectId,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        mana: Vec<crate::mana::ManaType>,
    },
    /// Rule 702.24a: `player` didn't pay the cumulative upkeep of `object`
    /// ("when a player doesn't pay this enchantment's cumulative upkeep"),
    /// just before they sacrifice it. Rides along: the object, the player.
    CumulativeUpkeepUnpaid { object: ObjectId, player: PlayerId },
    /// Rule 702.100d: a resolving evolve ability put one or more +1/+1
    /// counters on `object` ("whenever this creature evolves"). Rides
    /// along: the object.
    Evolved { object: ObjectId },
    /// Rule 702.110b: `exploiter` exploited a creature: its controller
    /// `player` sacrificed `sacrificed` (now in its new zone, `last_known` as
    /// it last existed, 603.10a) as its exploit ability resolved. Rides
    /// along: the exploiter and the player.
    Exploited {
        exploiter: ObjectId,
        sacrificed: ObjectId,
        player: PlayerId,
        last_known: Arc<LastKnown>,
    },
    /// Rule 603.2: a triggered ability of `source`, controlled by `player`,
    /// triggered (603.3: it will be put on the stack as `ability`, the id
    /// its stack entry gets). `cause` is the kind of the event that caused
    /// it to trigger (`None` for a state trigger, 603.8), and
    /// `cause_about_source` whether that event was about `source` itself
    /// ("a creature attacking causes a triggered ability of that creature to
    /// trigger"). Rides along: the ability (for `Effect::CopyAbility`) and
    /// the player.
    AbilityTriggered {
        ability: ObjectId,
        source: ObjectId,
        player: PlayerId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cause: Option<EventKind>,
        #[serde(default)]
        cause_about_source: bool,
        /// Rules 715.2 / 715.2d: it's its source's final chapter ability, a
        /// chapter ability with the greatest chapter number among them.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        final_chapter: bool,
    },
    /// Rule 701.23a: `player` searched `owner`'s library (701.23f: also
    /// when the search was replaced with searching part of it). Rides
    /// along: the player.
    Searched { player: PlayerId, owner: PlayerId },
    /// Rules 613.1b / 603.2: `player` gained control of the permanent
    /// `object` from `from`, its previous controller (a control-changing
    /// effect began or ended). The event is about `player`
    /// (`EventPredicate::Player`: "whenever an opponent gains control of a
    /// permanent"; `EventPredicate::PreviousController` is "from you").
    /// Rides along: the permanent and the player.
    ControlChanged {
        object: ObjectId,
        player: PlayerId,
        from: PlayerId,
    },
    /// Rule 705.2: `player` flipped `count` coins, as one instruction ("the
    /// first time you flip one or more coins each turn"). Rides along: the
    /// player; the amount is the number of coins. `won` is whether a
    /// called flip (one coin) was won (rules 705.2 / 705.3: "whenever you
    /// win a coin flip"); `None` for coins nobody called.
    CoinsFlipped {
        player: PlayerId,
        count: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        won: Option<bool>,
    },
    /// Rules 706.1-706.2: `player` rolled a d`sides`, showing `natural`,
    /// for a result of `result` after modifiers (one event for each die
    /// kept, 706.6). Rides along: the player; the amount is the result.
    DieRolled {
        player: PlayerId,
        sides: u32,
        natural: u32,
        result: i32,
    },
    /// Rules 309.4c / 701.49: `player` moved their venture marker into this
    /// room of `dungeon`. Rides along: the dungeon and the player.
    RoomEntered {
        player: PlayerId,
        dungeon: ObjectId,
        room: u32,
    },
    /// Rule 309.7: `player` completed this dungeon. Rides along: the
    /// player.
    DungeonCompleted {
        player: PlayerId,
        dungeon: crate::card::OracleId,
    },
    /// Rule 726.3: `player` became the monarch, `previous` (if anyone) no
    /// longer being it. Never for a player who was it already. Rides along:
    /// the player.
    BecameMonarch {
        player: PlayerId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        previous: Option<PlayerId>,
    },
    /// Rules 727.2 / 727.5: `player` took the initiative (also when they
    /// had it already). Rides along: the player.
    TookInitiative { player: PlayerId },
    /// Rule 701.61a: `player` foraged (exiled three cards from their
    /// graveyard or sacrificed a Food, as a cost or as an effect told them
    /// to), for "whenever you forage". Rides along: the player.
    Foraged { player: PlayerId },
    /// Rule 701.30: `player` clashed (701.30a: revealed the top card of
    /// their library, if they had one, and put it on the top or bottom);
    /// `won`: they won the clash (701.30d). Recorded for each clashing
    /// player once the clash ends ("whenever you clash", "whenever you
    /// clash and win": these trigger after the clash ends). Rides along:
    /// the player; the amount is 1 if they won, else 0.
    Clashed { player: PlayerId, won: bool },
    /// Rule 702.72c: `champion`'s champion ability, controlled by
    /// `player`, exiled `object` (the card in exile now, which a filter is
    /// matched against there): it is championed by `champion` ("when a
    /// Faerie is championed with this creature", `EventPredicate::Source`).
    /// Rides along: the championed card and the player.
    Championed {
        object: ObjectId,
        champion: ObjectId,
        player: PlayerId,
    },
    /// Rule 104.3: `player` lost the game (a state-based action, 704.5a-c;
    /// an effect, 104.3e; conceding, 104.3a; an opponent winning, 104.2b),
    /// for "whenever a player loses the game". Rides along: the player.
    PlayerLost { player: PlayerId },
    /// Rule 701.16a: `player` investigated (created a Clue token by
    /// investigating; "investigate N times" is N of these), for "whenever
    /// you investigate". Rides along: the player.
    Investigated { player: PlayerId },
    /// Rule 701.59a: `player` collected evidence (exiled cards with the
    /// total mana value asked for from their graveyard, as a cost or as an
    /// effect told them to; collect evidence 0 too), for "whenever you
    /// collect evidence". Rides along: the player.
    CollectedEvidence { player: PlayerId },
    /// Rule 702.174c: `player` gave a gift: an instant or sorcery spell they
    /// controlled whose gift cost was paid resolved, or the gift triggered
    /// ability of a permanent they controlled resolved. Rides along: the
    /// player.
    GaveGift { player: PlayerId },
    /// Rule 700.13: `player` committed a crime: they cast the spell, or
    /// activated or put on the stack the ability, `by`, which targets at
    /// least one opponent, permanent, spell or ability an opponent
    /// controls, or card in an opponent's graveyard (judged as its targets
    /// were chosen; once for the spell or ability, however many of its
    /// targets do). Rides along: the player.
    CommittedCrime { player: PlayerId, by: ObjectId },
    /// Rule 700.17: `player` chose one or more modes for a spell or
    /// ability — they "faced a dilemma": as the spell was cast (601.2b,
    /// `source` the card being cast, by its id before its costs were paid),
    /// as the ability was activated (602.2b) or as the triggered or reflexive
    /// ability was put on the stack (603.3c), `source` then the ability's
    /// source. Once per spell or ability, however many modes (spree and
    /// tiered spells included); never for no mode or a copy's copied modes
    /// (707.10). Under 700.2e the chooser may be an opponent of the spell's
    /// controller: the event is about whoever chose. Rides along: the
    /// player.
    ModesChosen { player: PlayerId, source: ObjectId },
    /// `player`'s spell, ability or cost had something chosen at random
    /// where the player would choose (rules 701.9b, 115.1, 700.2b): the
    /// cards they discarded, a target of their spell or ability, or its
    /// mode. One event however many cards, targets or modes. Rides along:
    /// the player.
    ChoseAtRandom {
        player: PlayerId,
        what: RandomChoice,
    },
    /// Rules 700.3 / 608.2d: a spell or ability with this `source` caused
    /// `player` (the first of them, if several) to guess, or to group cards
    /// or permanents into a pile: once for each spell or ability, however
    /// many guesses and piles. Rides along: the player.
    GuessedOrMadePiles { player: PlayerId, source: ObjectId },
    /// Rules 500.1 / 500.7: `player`'s turn began; `extra`: it was an
    /// extra turn. A skipped turn (614.10) never begins. Recorded as the
    /// turn begins and kept for the whole game ([`Window::ThisGame`]: "if
    /// you haven't begun an extra turn this game"); nothing triggers on it
    /// ("at the beginning of your turn" is the untap step's `StepBegan`).
    /// The event is about `player`.
    TurnBegan {
        player: PlayerId,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        extra: bool,
    },
}

/// The four bendings (rules 701.65 airbend, 701.66 earthbend, 701.67
/// waterbend, 702.189 firebending), as `GameEvent::Bent` records them.
#[derive(
    Copy,
    Clone,
    Debug,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum Bending {
    Air,
    Earth,
    Fire,
    Water,
}

/// What was chosen at random (`GameEvent::ChoseAtRandom`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub enum RandomChoice {
    /// Rule 701.9b: the cards discarded.
    Discard,
    /// Rules 115.1 / 601.2c: one or more targets.
    Targets,
    /// Rule 700.2b: one or more modes.
    Modes,
}

/// The kinds of [`GameEvent`], for [`EventFilter`].
#[derive(
    Copy,
    Clone,
    Debug,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum EventKind {
    ZoneChange,
    Entered,
    Sacrificed,
    Destroyed,
    Discarded,
    Cycled,
    Milled,
    SpellCast,
    SpellCountered,
    SpellCopied,
    Targeted,
    /// Rules 115.1 / 601.2c / 115.7: `GameEvent::TargetsChosen`.
    TargetsChosen,
    /// Rule 115.7b: `GameEvent::PutOnStackWithOneTarget`.
    PutOnStackWithOneTarget,
    AbilityActivated,
    ManaAbilityResolved,
    CountersPut,
    CountersRemoved,
    Tapped,
    Untapped,
    PhasedOut,
    PhasedIn,
    /// Rules 500.1 / 502.3: a permanent was untapped as the turn began.
    UntappedAsTurnBegan,
    Crewed,
    /// Rule 508.1a: `GameEvent::DidntAttack`.
    DidntAttack,
    Enlisted,
    /// Rule 701.43a: `GameEvent::Exerted`.
    Exerted,
    /// Rule 701.19a: `GameEvent::Regenerated`.
    Regenerated,
    BecameSaddled,
    BecamePlotted,
    BecameAttached,
    BecameRenowned,
    /// Rule 715.2d: `GameEvent::FinalChapterResolved`.
    FinalChapterResolved,
    /// Rule 701.14a: a creature fought.
    Fought,
    /// Rule 701.37a: `GameEvent::BecameMonstrous`.
    BecameMonstrous,
    /// Rule 701.54d: `GameEvent::RingTempted`.
    RingTempted,
    BecameSolved,
    /// Rule 702.143a: a card was foretold.
    Foretold,
    DamageDealt,
    SourceDealtDamage,
    RecipientDealtDamage,
    DamagePrevented,
    ShieldPrevented,
    LifeGained,
    LifeLost,
    PlayersDealtCombatDamage,
    /// Rule 701.38: `GameEvent::PlayersFinishedVoting`.
    PlayersFinishedVoting,
    Drew,
    RevealedAsDrawn,
    Shuffled,
    Scried,
    /// Rule 701.22a: `GameEvent::ScriedToBottom`.
    ScriedToBottom,
    Surveilled,
    Proliferated,
    StepBegan,
    Attacked,
    Blocks,
    Unblocked,
    LandPlayed,
    Bent,
    Connived,
    Explored,
    Discovered,
    Descended,
    FinishedMilling,
    ManifestedDread,
    Transformed,
    Mutated,
    DayNightChanged,
    TurnedFaceUp,
    DoorUnlocked,
    FullyUnlocked,
    LevelBecame,
    Trained,
    Mentored,
    EchoPaid,
    CumulativeUpkeepPaid,
    CumulativeUpkeepUnpaid,
    Evolved,
    Exploited,
    AbilityTriggered,
    Searched,
    ControlChanged,
    CoinsFlipped,
    DieRolled,
    RoomEntered,
    DungeonCompleted,
    BecameMonarch,
    TookInitiative,
    Foraged,
    /// Rule 701.30: `GameEvent::Clashed`.
    Clashed,
    /// Rule 702.72c: `GameEvent::Championed`.
    Championed,
    PlayerLost,
    Investigated,
    CollectedEvidence,
    GaveGift,
    CommittedCrime,
    /// Rule 700.17: a player faced a dilemma (chose modes).
    ModesChosen,
    /// `GameEvent::ChoseAtRandom`.
    ChoseAtRandom,
    /// Rule 700.3: `GameEvent::GuessedOrMadePiles`.
    GuessedOrMadePiles,
    /// Rules 500.1 / 500.7: a turn began.
    TurnBegan,
}

impl GameEvent {
    pub fn kind(&self) -> EventKind {
        use GameEvent as E;
        match self {
            E::ZoneChange { .. } => EventKind::ZoneChange,
            E::Entered { .. } => EventKind::Entered,
            E::Sacrificed { .. } => EventKind::Sacrificed,
            E::Destroyed { .. } => EventKind::Destroyed,
            E::Discarded { .. } => EventKind::Discarded,
            E::Cycled { .. } => EventKind::Cycled,
            E::Milled { .. } => EventKind::Milled,
            E::SpellCast { .. } => EventKind::SpellCast,
            E::SpellCountered { .. } => EventKind::SpellCountered,
            E::SpellCopied { .. } => EventKind::SpellCopied,
            E::Targeted { .. } | E::PlayerTargeted { .. } => EventKind::Targeted,
            E::TargetsChosen { .. } => EventKind::TargetsChosen,
            E::PutOnStackWithOneTarget { .. } => EventKind::PutOnStackWithOneTarget,
            E::AbilityActivated { .. } => EventKind::AbilityActivated,
            E::ManaAbilityResolved { .. } => EventKind::ManaAbilityResolved,
            E::CountersPut { .. } | E::PlayerCountersPut { .. } => EventKind::CountersPut,
            E::CountersRemoved { .. } | E::PlayerCountersRemoved { .. } => {
                EventKind::CountersRemoved
            }
            E::Tapped { .. } => EventKind::Tapped,
            E::Untapped { .. } => EventKind::Untapped,
            E::PhasedOut { .. } => EventKind::PhasedOut,
            E::PhasedIn { .. } => EventKind::PhasedIn,
            E::UntappedAsTurnBegan { .. } => EventKind::UntappedAsTurnBegan,
            E::Crewed { .. } => EventKind::Crewed,
            E::DidntAttack { .. } => EventKind::DidntAttack,
            E::Enlisted { .. } => EventKind::Enlisted,
            E::Exerted { .. } => EventKind::Exerted,
            E::BecameSaddled { .. } => EventKind::BecameSaddled,
            E::Regenerated { .. } => EventKind::Regenerated,
            E::BecamePlotted { .. } => EventKind::BecamePlotted,
            E::BecameAttached { .. } => EventKind::BecameAttached,
            E::BecameRenowned { .. } => EventKind::BecameRenowned,
            E::FinalChapterResolved { .. } => EventKind::FinalChapterResolved,
            E::Fought { .. } => EventKind::Fought,
            E::BecameMonstrous { .. } => EventKind::BecameMonstrous,
            E::RingTempted { .. } => EventKind::RingTempted,
            E::BecameSolved { .. } => EventKind::BecameSolved,
            E::Foretold { .. } => EventKind::Foretold,
            E::DamageDealt { .. } => EventKind::DamageDealt,
            E::SourceDealtDamage { .. } => EventKind::SourceDealtDamage,
            E::RecipientDealtDamage { .. } => EventKind::RecipientDealtDamage,
            E::DamagePrevented { .. } => EventKind::DamagePrevented,
            E::ShieldPrevented { .. } => EventKind::ShieldPrevented,
            E::LifeGained { .. } => EventKind::LifeGained,
            E::LifeLost { .. } => EventKind::LifeLost,
            E::PlayersDealtCombatDamage { .. } => EventKind::PlayersDealtCombatDamage,
            E::PlayersFinishedVoting { .. } => EventKind::PlayersFinishedVoting,
            E::Drew { .. } => EventKind::Drew,
            E::RevealedAsDrawn { .. } => EventKind::RevealedAsDrawn,
            E::Shuffled { .. } => EventKind::Shuffled,
            E::Scried { .. } => EventKind::Scried,
            E::ScriedToBottom { .. } => EventKind::ScriedToBottom,
            E::Surveilled { .. } => EventKind::Surveilled,
            E::Proliferated { .. } => EventKind::Proliferated,
            E::StepBegan { .. } => EventKind::StepBegan,
            E::Attacked { .. } => EventKind::Attacked,
            E::Blocks { .. } => EventKind::Blocks,
            E::Unblocked { .. } => EventKind::Unblocked,
            E::LandPlayed { .. } => EventKind::LandPlayed,
            E::Bent { .. } => EventKind::Bent,
            E::Connived { .. } => EventKind::Connived,
            E::Explored { .. } => EventKind::Explored,
            E::Discovered { .. } => EventKind::Discovered,
            E::Descended { .. } => EventKind::Descended,
            E::FinishedMilling { .. } => EventKind::FinishedMilling,
            E::ManifestedDread { .. } => EventKind::ManifestedDread,
            E::Searched { .. } => EventKind::Searched,
            E::Transformed { .. } => EventKind::Transformed,
            E::Mutated { .. } => EventKind::Mutated,
            E::DayNightChanged { .. } => EventKind::DayNightChanged,
            E::ControlChanged { .. } => EventKind::ControlChanged,
            E::CoinsFlipped { .. } => EventKind::CoinsFlipped,
            E::DieRolled { .. } => EventKind::DieRolled,
            E::RoomEntered { .. } => EventKind::RoomEntered,
            E::DungeonCompleted { .. } => EventKind::DungeonCompleted,
            E::BecameMonarch { .. } => EventKind::BecameMonarch,
            E::TookInitiative { .. } => EventKind::TookInitiative,
            E::Foraged { .. } => EventKind::Foraged,
            E::Clashed { .. } => EventKind::Clashed,
            E::Championed { .. } => EventKind::Championed,
            E::PlayerLost { .. } => EventKind::PlayerLost,
            E::Investigated { .. } => EventKind::Investigated,
            E::CollectedEvidence { .. } => EventKind::CollectedEvidence,
            E::GaveGift { .. } => EventKind::GaveGift,
            E::CommittedCrime { .. } => EventKind::CommittedCrime,
            E::ModesChosen { .. } => EventKind::ModesChosen,
            E::ChoseAtRandom { .. } => EventKind::ChoseAtRandom,
            E::GuessedOrMadePiles { .. } => EventKind::GuessedOrMadePiles,
            E::TurnBegan { .. } => EventKind::TurnBegan,
            E::TurnedFaceUp { .. } => EventKind::TurnedFaceUp,
            E::DoorUnlocked { .. } => EventKind::DoorUnlocked,
            E::FullyUnlocked { .. } => EventKind::FullyUnlocked,
            E::LevelBecame { .. } => EventKind::LevelBecame,
            E::Trained { .. } => EventKind::Trained,
            E::Mentored { .. } => EventKind::Mentored,
            E::EchoPaid { .. } => EventKind::EchoPaid,
            E::CumulativeUpkeepPaid { .. } => EventKind::CumulativeUpkeepPaid,
            E::CumulativeUpkeepUnpaid { .. } => EventKind::CumulativeUpkeepUnpaid,
            E::Evolved { .. } => EventKind::Evolved,
            E::Exploited { .. } => EventKind::Exploited,
            E::AbilityTriggered { .. } => EventKind::AbilityTriggered,
        }
    }

    /// The players the event is about (`EventPredicate::Player`): who did
    /// it, or whom it happened to.
    pub fn players(&self) -> &[PlayerId] {
        use GameEvent as E;
        use std::slice::from_ref;
        match self {
            E::ZoneChange { player, .. }
            | E::Sacrificed { player, .. }
            | E::Exploited { player, .. }
            | E::CumulativeUpkeepUnpaid { player, .. }
            | E::Destroyed { player, .. }
            | E::Discarded { player, .. }
            | E::Cycled { player, .. }
            | E::Milled { player, .. }
            | E::FinishedMilling { player, .. }
            | E::BecamePlotted { player, .. }
            | E::SpellCast { caster: player, .. }
            | E::SpellCountered { by: player, .. }
            | E::SpellCopied {
                controller: player, ..
            }
            | E::Targeted { player, .. }
            | E::PlayerTargeted { player, .. }
            | E::TargetsChosen { player, .. }
            | E::PutOnStackWithOneTarget { player, .. }
            | E::AbilityActivated { player, .. }
            | E::ControlChanged { player, .. }
            | E::CoinsFlipped { player, .. }
            | E::DieRolled { player, .. }
            | E::RoomEntered { player, .. }
            | E::DungeonCompleted { player, .. }
            | E::BecameMonarch { player, .. }
            | E::TookInitiative { player }
            | E::CountersPut { by: player, .. }
            | E::PlayerCountersPut { by: player, .. }
            | E::DamagePrevented { player, .. }
            | E::LifeGained { player, .. }
            | E::LifeLost { player, .. }
            | E::Drew { player, .. }
            | E::RevealedAsDrawn { player, .. }
            | E::Shuffled { player, .. }
            | E::Scried { player, .. }
            | E::ScriedToBottom { player, .. }
            | E::RingTempted { player, .. }
            | E::Surveilled { player }
            | E::Proliferated { player }
            | E::StepBegan { player, .. }
            | E::Attacked { player, .. }
            | E::Enlisted { player, .. }
            | E::Exerted { player, .. }
            | E::AbilityTriggered { player, .. }
            | E::LandPlayed { player, .. }
            | E::Bent { player, .. }
            | E::Foraged { player }
            | E::Clashed { player, .. }
            | E::Championed { player, .. }
            | E::PlayerLost { player }
            | E::Investigated { player }
            | E::CollectedEvidence { player }
            | E::GaveGift { player }
            | E::CommittedCrime { player, .. }
            | E::ModesChosen { player, .. }
            | E::ChoseAtRandom { player, .. }
            | E::GuessedOrMadePiles { player, .. }
            | E::TurnBegan { player, .. }
            | E::Searched { player, .. }
            | E::DoorUnlocked { player, .. }
            | E::BecameSolved { player, .. }
            | E::Foretold { player, .. }
            | E::FullyUnlocked { player, .. }
            | E::Connived { player, .. }
            | E::Explored { player, .. }
            | E::Discovered { player, .. }
            | E::Descended { player, .. }
            | E::ManifestedDread { player, .. } => from_ref(player),
            E::TurnedFaceUp { player, .. } => player.as_slice(),
            E::CountersRemoved { by, .. } | E::PlayerCountersRemoved { by, .. } => by.as_slice(),
            E::UntappedAsTurnBegan { controller, .. } => from_ref(controller),
            E::DamageDealt { player, .. } | E::RecipientDealtDamage { player, .. } => {
                player.as_slice()
            }
            E::Entered { controller, .. } => controller.as_slice(),
            E::PlayersDealtCombatDamage { players } => players,
            E::ManaAbilityResolved { .. }
            | E::PlayersFinishedVoting { .. }
            | E::Tapped { .. }
            | E::Untapped { .. }
            | E::PhasedOut { .. }
            | E::PhasedIn { .. }
            | E::DidntAttack { .. }
            | E::Crewed { .. }
            | E::BecameSaddled { .. }
            | E::Regenerated { .. }
            | E::BecameAttached { .. }
            | E::BecameRenowned { .. }
            | E::FinalChapterResolved { .. }
            | E::Fought { .. }
            | E::BecameMonstrous { .. }
            | E::SourceDealtDamage { .. }
            | E::ShieldPrevented { .. }
            | E::Blocks { .. }
            | E::Unblocked { .. }
            | E::DayNightChanged { .. }
            | E::Trained { .. }
            | E::Mentored { .. }
            | E::EchoPaid { .. }
            | E::CumulativeUpkeepPaid { .. }
            | E::Evolved { .. }
            | E::Transformed { .. }
            | E::Mutated { .. }
            | E::LevelBecame { .. } => &[],
        }
    }

    /// Rule 115.1: `target` became a target of the spell or ability `by`,
    /// controlled by `player` (`by_ability`: an activated or triggered
    /// ability); `None` for a target left unchosen.
    pub fn became_target(
        target: crate::target::Target,
        by: ObjectId,
        player: PlayerId,
        by_ability: bool,
    ) -> Option<GameEvent> {
        match target {
            crate::target::Target::Object(object) => Some(GameEvent::Targeted {
                object,
                by,
                player,
                by_ability,
                by_backup: false,
                by_activated: false,
                creature_of: None,
                ability_source: None,
            }),
            crate::target::Target::Player(target) => Some(GameEvent::PlayerTargeted {
                target,
                by,
                player,
                by_ability,
                by_activated: false,
                ability_source: None,
            }),
            crate::target::Target::Unchosen => None,
        }
    }

    /// The objects the event is about (`EventPredicate::Object`); for
    /// blocks, the blocking creatures.
    pub fn objects(&self) -> Vec<ObjectId> {
        use GameEvent as E;
        match self {
            E::ZoneChange { object, .. }
            | E::Entered { object, .. }
            | E::Sacrificed { object, .. }
            | E::Exploited {
                exploiter: object, ..
            }
            | E::Championed { object, .. }
            | E::Destroyed { object, .. }
            | E::Discarded { card: object, .. }
            | E::Cycled { card: object, .. }
            | E::Milled { card: object, .. }
            | E::SpellCast { spell: object, .. }
            | E::SpellCountered { spell: object, .. }
            | E::SpellCopied { spell: object, .. }
            | E::Targeted { object, .. }
            | E::CountersPut { object, .. }
            | E::CountersRemoved { object, .. }
            | E::Tapped { object, .. }
            | E::Untapped { object }
            | E::PhasedOut { object }
            | E::PhasedIn { object }
            | E::UntappedAsTurnBegan { object, .. }
            | E::Crewed { object, .. }
            | E::DidntAttack { object }
            | E::Enlisted {
                attacker: object, ..
            }
            | E::Exerted {
                permanent: object, ..
            }
            | E::BecameSaddled { object }
            | E::Regenerated { object }
            | E::BecamePlotted { object, .. }
            | E::BecameAttached { object, .. }
            | E::BecameRenowned { object }
            | E::FinalChapterResolved { object }
            | E::Fought { object, .. }
            | E::BecameMonstrous { object, .. }
            | E::RevealedAsDrawn { card: object, .. }
            | E::LandPlayed { land: object, .. }
            | E::Connived { object, .. }
            | E::Explored { object, .. }
            | E::Descended { card: object, .. }
            | E::Trained { object }
            | E::Mentored { mentor: object, .. }
            | E::EchoPaid { object }
            | E::CumulativeUpkeepPaid { object, .. }
            | E::CumulativeUpkeepUnpaid { object, .. }
            | E::Evolved { object }
            | E::Transformed { object }
            | E::Mutated { object }
            | E::ControlChanged { object, .. }
            | E::TurnedFaceUp { object, .. }
            | E::DoorUnlocked { object, .. }
            | E::BecameSolved { object, .. }
            | E::Foretold { card: object, .. }
            | E::FullyUnlocked { object, .. }
            | E::LevelBecame { object, .. } => vec![*object],
            E::Discovered { card, .. } => card.iter().copied().collect(),
            E::RingTempted { bearer, .. } => bearer.iter().copied().collect(),
            E::DamageDealt { object, .. }
            | E::RecipientDealtDamage { object, .. }
            | E::ShieldPrevented { source: object, .. }
            | E::Drew { card: object, .. } => object.iter().copied().collect(),
            E::ManifestedDread { milled, .. } => milled.clone(),
            E::FinishedMilling { cards, .. } => cards.clone(),
            E::Attacked { attackers, .. } | E::Unblocked { attackers } => attackers.clone(),
            E::Blocks { blocks, .. } => {
                let mut blockers: Vec<ObjectId> = vec![];
                for (b, _) in blocks {
                    if !blockers.contains(b) {
                        blockers.push(*b);
                    }
                }
                blockers
            }
            // Rule 113.7: "an ability of [object]".
            E::AbilityActivated { source, .. } => vec![*source],
            E::ManaAbilityResolved { .. }
            | E::DamagePrevented { .. }
            | E::SourceDealtDamage { .. }
            | E::LifeGained { .. }
            | E::LifeLost { .. }
            | E::PlayersDealtCombatDamage { .. }
            | E::PlayersFinishedVoting { .. }
            | E::Shuffled { .. }
            | E::Scried { .. }
            | E::ScriedToBottom { .. }
            | E::Surveilled { .. }
            | E::Proliferated { .. }
            | E::AbilityTriggered { .. }
            | E::Bent { .. }
            | E::Foraged { .. }
            | E::Clashed { .. }
            | E::PlayerLost { .. }
            | E::Investigated { .. }
            | E::CollectedEvidence { .. }
            | E::GaveGift { .. }
            | E::CommittedCrime { .. }
            | E::ModesChosen { .. }
            | E::ChoseAtRandom { .. }
            | E::GuessedOrMadePiles { .. }
            | E::TurnBegan { .. }
            | E::PlayerTargeted { .. }
            | E::TargetsChosen { .. }
            | E::PutOnStackWithOneTarget { .. }
            | E::PlayerCountersPut { .. }
            | E::PlayerCountersRemoved { .. }
            | E::Searched { .. }
            | E::CoinsFlipped { .. }
            | E::DieRolled { .. }
            | E::DungeonCompleted { .. }
            | E::BecameMonarch { .. }
            | E::TookInitiative { .. }
            | E::DayNightChanged { .. }
            | E::StepBegan { .. } => vec![],
            E::RoomEntered { dungeon, .. } => vec![*dungeon],
        }
    }

    /// Whether the event is about `object`.
    pub fn is_about(&self, object: ObjectId) -> bool {
        use GameEvent as E;
        match self {
            E::Attacked { attackers, .. } | E::Unblocked { attackers } => {
                attackers.contains(&object)
            }
            _ => self.objects().contains(&object),
        }
    }

    /// The sources of the event (`EventPredicate::Source` matches if one
    /// does): its `source`, or each source that dealt the damage a
    /// recipient was dealt at once (`RecipientDealtDamage`).
    pub fn sources(&self) -> Vec<ObjectId> {
        match self {
            GameEvent::RecipientDealtDamage { sources, .. } => sources.clone(),
            _ => self.source().into_iter().collect(),
        }
    }

    /// The source of the event (`EventPredicate::Source`): what dealt the
    /// damage, the spell or ability that targeted, the permanent whose
    /// ability was activated or resolved, what revealed a card, what a
    /// permanent was tapped to pay for.
    pub fn source(&self) -> Option<ObjectId> {
        use GameEvent as E;
        match self {
            E::DamageDealt { source, .. }
            | E::SourceDealtDamage { source, .. }
            | E::AbilityActivated { source, .. }
            | E::ManaAbilityResolved { source, .. }
            | E::RevealedAsDrawn { source, .. }
            | E::AbilityTriggered { source, .. }
            | E::Targeted { by: source, .. }
            | E::PlayerTargeted { by: source, .. }
            | E::TargetsChosen { by: source, .. }
            | E::PutOnStackWithOneTarget { entry: source, .. }
            | E::ShieldPrevented { origin: source, .. }
            | E::GuessedOrMadePiles { source, .. }
            | E::LifeGained {
                source: Some(source),
                ..
            }
            | E::BecameAttached {
                attachment: source, ..
            }
            | E::Championed {
                champion: source, ..
            }
            | E::Tapped {
                cost_of: Some(source),
                ..
            } => Some(*source),
            _ => None,
        }
    }

    /// Rule 603.2: the other object or player a triggered ability may refer
    /// to, besides the one it's about, `riding` ("that creature", "that
    /// source", "that ability"): `Objects::TriggeringOther`. For `Targeted`,
    /// the object that became the target (the spell or ability is
    /// `Objects::Triggering`); for `DamageDealt`, the source when the damaged
    /// permanent is that one, else the damaged permanent; for `AbilityActivated`,
    /// the ability on the stack; for `Tapped`, what it was tapped to pay for
    /// (the Vehicle it crewed, the permanent whose ability it is); for `BecameAttached`, the Aura, Equipment or
    /// Fortification.
    pub fn related(&self, riding: Option<crate::target::Target>) -> Option<crate::target::Target> {
        use crate::target::Target;
        use GameEvent as E;
        match self {
            E::Targeted { object, .. } => Some(Target::Object(*object)),
            E::DamageDealt { source, object, .. } => {
                if riding == Some(Target::Object(*source)) {
                    object.map(Target::Object)
                } else {
                    Some(Target::Object(*source))
                }
            }
            E::AbilityActivated { ability, .. } => ability.map(Target::Object),
            E::SpellCopied { original, .. } => original.map(Target::Object),
            E::Tapped { cost_of, .. } => cost_of.map(Target::Object),
            // Rule 702.154c: "the enlisted creature".
            E::Enlisted { enlisted, .. } => Some(Target::Object(*enlisted)),
            // Rule 702.134c: the creature that was mentored.
            E::Mentored { mentored, .. } => Some(Target::Object(*mentored)),
            // Rule 603.2: "that Aura" / "that Equipment".
            E::BecameAttached { attachment, .. } => Some(Target::Object(*attachment)),
            // Rule 702.110b: "the exploited creature" (as it last existed,
            // 608.2h).
            E::Exploited { sacrificed, .. } => Some(Target::Object(*sacrificed)),
            _ => None,
        }
    }

    /// The number the event carries (`Amount::EventAmount`,
    /// `Amount::SumEvents`, `EventPredicate::AmountAtLeast`).
    pub fn amount(&self) -> i32 {
        use GameEvent as E;
        match self {
            E::DamageDealt { amount, .. }
            | E::SourceDealtDamage { amount, .. }
            | E::RecipientDealtDamage { amount, .. }
            | E::DamagePrevented { amount, .. }
            | E::ShieldPrevented { amount, .. }
            | E::LifeGained { amount, .. }
            | E::LifeLost { amount, .. }
            | E::ManaAbilityResolved { amount, .. } => *amount,
            E::CountersPut { count, .. }
            | E::PlayerCountersPut { count, .. }
            | E::CountersRemoved { count, .. }
            | E::PlayerCountersRemoved { count, .. } => *count as i32,
            E::AbilityActivated {
                loyalty_removed, ..
            } => *loyalty_removed as i32,
            E::Attacked { attackers, .. } => attackers.len() as i32,
            E::FinishedMilling { cards, .. } => cards.len() as i32,
            E::LevelBecame { level, .. } => *level as i32,
            E::CoinsFlipped { count, .. } => *count as i32,
            E::DieRolled { result, .. } => *result,
            E::Discovered { n, .. } => *n as i32,
            // Rule 701.37c: the X of "monstrosity X".
            E::BecameMonstrous { n, .. } => *n as i32,
            E::Scried { looked, .. } => *looked as i32,
            E::ScriedToBottom { count, .. } => *count as i32,
            // Rule 702.122c.
            E::Crewed { by, .. } => *by as i32,
            E::SpellCast { mana_spent, .. } => *mana_spent as i32,
            // Rule 701.30d: 1 for a clash won.
            E::Clashed { won, .. } => i32::from(*won),
            _ => 0,
        }
    }

    /// The mana the event spent (rule 702.24a: a cumulative upkeep
    /// payment's), for `Amount::EventManaSpent`.
    pub fn mana_spent(&self) -> &[crate::mana::ManaType] {
        match self {
            GameEvent::CumulativeUpkeepPaid { mana, .. } => mana,
            _ => &[],
        }
    }

    /// Where a moved object came from and went (`EventPredicate::From` /
    /// `EventPredicate::To`); entering is a move to the battlefield.
    pub fn zones(&self) -> (Option<Zone>, Option<Zone>) {
        match self {
            GameEvent::ZoneChange {
                from,
                to,
                melded_card,
                ..
            } => ((!melded_card).then_some(*from), Some(*to)),
            // Rule 603.6a: "enters from a graveyard" / "from exile".
            GameEvent::Entered { from, .. } => (*from, Some(Zone::Battlefield)),
            // Rule 305.1: a land played from a zone; 601.2a: a spell cast
            // from one.
            GameEvent::LandPlayed { from, .. } => (Some(*from), Some(Zone::Battlefield)),
            GameEvent::SpellCast { from, .. } => (Some(*from), Some(Zone::Stack)),
            // Rule 602.1: an ability activated of an object in a zone.
            GameEvent::AbilityActivated { from, .. } => (*from, None),
            _ => (None, None),
        }
    }

    /// The recorded snapshot of the object the event is about: how it last
    /// existed on the battlefield (603.10a), a spell as it was cast, or a
    /// permanent as it entered or was tapped to pay a cost.
    /// Rule 603.10: the record of `object` this event keeps: an
    /// attacker as it was declared, a creature as it blocked or was blocked,
    /// or the event's one record.
    pub fn record_of(&self, object: ObjectId) -> Option<&LastKnown> {
        match self {
            GameEvent::Attacked {
                attackers,
                as_declared,
                ..
            } => attackers
                .iter()
                .position(|a| *a == object)
                .and_then(|i| as_declared.get(i)),
            GameEvent::Blocks { as_it_was, .. } => as_it_was
                .iter()
                .find(|(id, _)| *id == object)
                .map(|(_, was)| was),
            _ => self.last_known(),
        }
    }

    pub fn last_known(&self) -> Option<&LastKnown> {
        match self {
            GameEvent::ZoneChange { last_known, .. } => last_known.as_deref(),
            GameEvent::Sacrificed { last_known, .. } | GameEvent::Destroyed { last_known, .. } => {
                Some(last_known)
            }
            GameEvent::SpellCast { cast, .. } => Some(cast),
            GameEvent::Entered { as_entered, .. } => as_entered.as_deref(),
            GameEvent::Tapped { as_tapped, .. } => as_tapped.as_deref(),
            _ => None,
        }
    }

    /// Rules 603.6c / 603.10a: the event is about an object leaving the
    /// battlefield, so abilities and filters look back at it.
    pub fn left_battlefield(&self) -> bool {
        match self {
            GameEvent::ZoneChange {
                from, melded_card, ..
            } => *from == Zone::Battlefield && !melded_card,
            GameEvent::Sacrificed { .. } | GameEvent::Destroyed { .. } => true,
            _ => false,
        }
    }

    /// Rule 603.10a: the event looks back in time, so what it is about is
    /// judged as it was before it (its `last_known`): an object leaving the
    /// battlefield, a card leaving a graveyard, a sacrifice, and an object
    /// all players could see put into a hand or library. Any other zone
    /// change is about the object in the zone it went to.
    pub fn looks_back(&self) -> bool {
        match self {
            GameEvent::ZoneChange { from, to, .. } if !self.left_battlefield() => {
                matches!(from, Zone::Graveyard(_))
                    || (matches!(to, Zone::Hand(_) | Zone::Library(_))
                        && matches!(from, Zone::Stack | Zone::Exile | Zone::Command))
            }
            _ => self.left_battlefield(),
        }
    }

    /// The permanent a zone change put onto the battlefield from another
    /// zone. Rule 603.10a: the zone change is about the zone it left ("a
    /// card leaves your graveyard" looks back in time), where the card
    /// wasn't a permanent, so its own abilities don't see it; it sees
    /// itself enter through [`GameEvent::Entered`] (603.6a).
    pub fn moved_onto_battlefield(&self) -> Option<ObjectId> {
        match self {
            GameEvent::ZoneChange {
                object,
                to: Zone::Battlefield,
                ..
            } => Some(*object),
            _ => None,
        }
    }

    /// The event moved its object to the zone it is in now, so a filter is
    /// matched against it there, whatever zone the filter names (the
    /// event's zones say where it went).
    pub fn moved_object(&self) -> bool {
        matches!(
            self,
            GameEvent::ZoneChange { .. }
                | GameEvent::Discarded { .. }
                | GameEvent::Cycled { .. }
                | GameEvent::Milled { .. }
                | GameEvent::FinishedMilling { .. }
                | GameEvent::RevealedAsDrawn { .. }
                | GameEvent::Drew { .. }
                | GameEvent::Championed { .. }
        )
    }
}

/// A condition on an event, part of an [`EventFilter`]. Relative words
/// ("you", "this") are evaluated for the ability's controller and source.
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
#[walk(node = event_predicate)]
pub enum EventPredicate {
    /// Targets chosen (`GameEvent::TargetsChosen`) by changing them as a
    /// spell or ability resolved whose source matches: "changing targets
    /// this way doesn't trigger abilities of permanents named [this]" is
    /// `Not` of it.
    TargetsChangedBy(ObjectFilter),
    /// The player the event is about (see [`GameEvent::players`]; any of
    /// them if several) is "you" / an opponent / anyone. Fails for events
    /// about no player.
    Player(Who),
    /// The player the event is about is the one `PlayerRef` names ("target
    /// player"), evaluated for the resolving spell or ability.
    PlayerIs(PlayerRef),
    /// An object the event is about matches (rule 603.10a: judged as it
    /// last existed on the battlefield if the event took it from there;
    /// otherwise as it is now, or as it last existed if it has left the
    /// battlefield since, 608.2h). For events about several objects
    /// (attackers, blockers) a trigger triggers once for each matching one
    /// (rule 508.3a) and a count counts each.
    Object(ObjectFilter),
    /// The event's source (see [`GameEvent::source`]) matches.
    Source(ObjectFilter),
    /// A moved object came from this zone; an ability was activated of an
    /// object in it.
    From(FilterZone),
    /// A moved object went to this zone.
    To(FilterZone),
    /// Damage is (not) combat damage (rule 120.2a / 120.2b).
    Combat(bool),
    /// The event's amount is at least this.
    AmountAtLeast(i32),
    /// At least `n` of the objects the event is about match the filter
    /// (rules 508.1, 603.2: "whenever you attack with two or more creatures
    /// with flying"): the event matches once, as a whole, unlike `Object`.
    ObjectsAtLeast { filter: ObjectFilter, n: u32 },
    /// The event's amount is at most this.
    AmountAtMost(i32),
    /// The event's amount is even ("each even result", rule 706.2); zero is.
    AmountEven,
    /// Counters put or removed are of this kind.
    Counter(CounterKind),
    /// Rule 122.7: the counters put included the Nth of their kind on the
    /// object: it had fewer than N before and N or more after.
    NthCounter(u32),
    /// The counters removed were the last of their kind on the object.
    LastCounter,
    /// A die roll (`GameEvent::DieRolled`) whose natural result is this
    /// (rule 706.2: "a natural 20").
    NaturalResult(u32),
    /// A die roll whose natural result is the die's highest (rules 706.1a,
    /// 706.2: N on a dN).
    HighestNaturalResult,
    /// A called coin flip (`GameEvent::CoinsFlipped`) that was won (`true`)
    /// or lost (rules 705.2, 705.3: "whenever you win a coin flip").
    FlipWon(bool),
    /// The venture marker moved into the room at this index
    /// (`GameEvent::RoomEntered`, rule 309.4c).
    Room(u32),
    /// A step that began is this one.
    Step(Step),
    /// An ability activated is a loyalty ability (rule 606.2).
    LoyaltyAbility,
    /// An ability activated with {T} in its activation cost (rule 602.1a);
    /// without it when negated.
    TapInCost(bool),
    /// An ability activated with {X} in its activation cost (rules 107.3,
    /// 602.1a): the mana symbol, not another cost that X is part of ("Remove
    /// X counters"). A spell with {X} in its mana cost is a filter's
    /// (`ObjectFilter::x_in_mana_cost`).
    XInCost,
    /// At least this much mana was spent to activate the ability activated
    /// or cast the spell cast (rules 602.2b, 601.2h: "by spending four or
    /// more mana to activate it").
    ManaSpentAtLeast(u32),
    /// One or more permanents were sacrificed to pay the costs of the
    /// activated ability (rules 602.2b, 701.21a): "if one or more permanents
    /// were sacrificed to activate it". One sacrificed for mana doesn't count.
    SacrificedToActivate,
    /// Life was paid for the costs of the activated ability (rules 602.2b,
    /// 119.4); how much is `Amount::LifePaidToActivate`.
    LifePaidToActivate,
    /// Mana from a source matching the filter was spent to cast the spell or
    /// activate the ability (rules 106.3, 601.2h, 602.2b), judged as it was
    /// when the mana was spent (608.2h: a sacrificed Treasure).
    ManaSpentFrom(ObjectFilter),
    /// The ability that triggered is the final chapter ability of its source
    /// (rule 715.2d; `GameEvent::AbilityTriggered`).
    FinalChapter,
    /// An ability activated is one of that keyword's abilities: an exhaust
    /// ability (rule 702.177a), a power-up ability (702.193a), a ninjutsu
    /// ability (702.49a: "whenever you activate a ninjutsu ability").
    KeywordAbility(crate::ability::ActivatedKeyword),
    /// `KeywordAbility(Exhaust)`, as it was saved before the other
    /// keywords; still loads, and means the same.
    ExhaustAbility,
    /// The ability activated may be a mana ability (rule 605.1a). Without
    /// it, `EventKind::AbilityActivated` matches only abilities that aren't
    /// mana abilities, what "whenever you activate an ability that isn't a
    /// mana ability" says; "whenever you activate an exhaust ability"
    /// counts mana abilities too, and so does a permanent "that was activated
    /// this turn" (700.10).
    IncludingManaAbilities,
    /// The ability activated is a mana ability (rule 605.1a); with
    /// `TapInCost(true)`, its source was tapped for mana (106.12).
    ManaAbility,
    /// An ability activated (or a mana ability resolved) is the asking
    /// ability itself: the same ability of the same object ("if this ability has been activated four or
    /// more times this turn"; rule 400.7: the object, not the card, so an
    /// ability of that card after a zone change is another one).
    ThisAbility,
    /// Damage dealt included excess damage (rule 120.10).
    Excess,
    /// Of the damage a source dealt at once (`GameEvent::SourceDealtDamage`),
    /// at least one permanent or player was dealt exactly this much ("if at
    /// least one permanent or player was dealt exactly 2 of that damage");
    /// with `player`, a player it describes ("a source you control deals
    /// exactly 1 damage to you"). Rule 120.9: only what that source dealt.
    DealtExactly {
        amount: i32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        player: Option<crate::ability::Who>,
    },
    /// A library searched was the searching player's own ("searches their
    /// library", rule 701.23a).
    OwnLibrary,
    /// What became a target was targeted by an activated or triggered
    /// ability (`true`) or by a spell (`false`) (rules 115.1, 113.1c).
    TargetedByAbility(bool),
    /// What became a target was targeted by an activated ability (rules
    /// 602.1, 113.3b), a copy of one included (707.10), as it was activated
    /// or given new targets (115.7): "becomes the target of an activated
    /// ability".
    TargetedByActivatedAbility,
    /// Rule 115.1: the spell cast or the ability activated targeted, as its
    /// targets were chosen, at least one creature this player (relative to
    /// the asker) controlled then ("the first activated ability you
    /// activate that targets a creature you control"), whatever became of
    /// the creature since. `Targets` judges each target as it is now.
    TargetedCreatureOf(crate::ability::Who),
    /// What became a target was targeted by an ability whose source (rule
    /// 113.7a: the object it came from) matches, as that object is now or
    /// last existed ("the target of an ability of a land you control named
    /// ...").
    AbilitySource(crate::target::ObjectFilter),
    /// The permanent the event is about was controlled by this player
    /// (relative to the asker) when it happened, whoever controls it now:
    /// for counters put on it (rule 122.6), the controller then; for an
    /// entering permanent, the one it entered under (110.2); for damage
    /// dealt to it, its controller as it was dealt (110.2; in a save from
    /// before that was recorded, as it is now or last existed).
    ControlledThen(crate::ability::Who),
    /// The damage's source was controlled by this player (relative to the
    /// asker) as it dealt the damage, whoever controls it now (rules 108.4,
    /// 110.2: "sources you controlled dealt damage this turn"); for an
    /// event saved without it, its controller now or as it last existed.
    SourceControlledThen(crate::ability::Who),
    /// What became a target was targeted by a backup ability (rule
    /// 702.165a): "whenever a creature you control becomes the target of a
    /// backup ability".
    BackupAbility,
    /// What targets it targets nothing else (`GameEvent::Targeted`): "becomes
    /// the target of a spell or ability that targets only it". Rule 115.9c:
    /// one object or player is all its targets, however many times.
    TargetsOnlyIt,
    /// What became a target is a player, not an object (rule 115.1: a
    /// player can be a target; `GameEvent::PlayerTargeted`): "whenever a
    /// player or permanent becomes the target of ..." is a `Trigger::AnyOf`
    /// of this and a `Targeted` filter on permanents.
    TargetIsPlayer,
    /// The player who became the target is "you" / an opponent (rule
    /// 115.1; `GameEvent::PlayerTargeted`): "whenever you become the target
    /// of a spell or ability an opponent controls" (`Player` is about the
    /// targeting spell's controller).
    TargetPlayer(crate::ability::Who),
    /// The counters were put on, or removed from, a player who is "you" /
    /// an opponent (rules 122.1 / 122.6: the player who gets or loses them,
    /// `GameEvent::PlayerCountersPut` and `PlayerCountersRemoved`, whoever
    /// did it; `Player` is about the one who did): "whenever you get one or
    /// more {E}" (107.14).
    CountersOnPlayer(crate::ability::Who),
    /// The event was caused by a spell or ability whose controller is
    /// "you" / an opponent (rule 603.2: "a spell or ability an opponent
    /// controls causes ..."; `ZoneChange`, `Destroyed`, `Discarded` and
    /// `Shuffled` record it, as does `LifeLost`); for
    /// `Tapped`, the player who tapped it is "you" / an opponent (701.26a:
    /// "whenever you tap an untapped creature an opponent controls").
    CauseControlledBy(crate::ability::Who),
    /// The element bent is this one (`GameEvent::Bent`).
    Bending(Bending),
    /// The permanent became tapped to pay one of these costs
    /// (`GameEvent::Tapped`): a teamwork cost (rule 702.194a), as it crewed
    /// a Vehicle (702.122b) or saddled a Mount (702.171c).
    TappedToPay(Vec<crate::ability::TapCost>),
    /// The permanent became tapped to pay a cost of an object matching the
    /// filter (`GameEvent::Tapped::cost_of`), as it is now or last existed:
    /// with `attached_self()`, "[this]" is what it crewed (rule 702.122c).
    TappedForCostOf(crate::target::ObjectFilter),
    /// Rule 508.1f: the permanent became tapped as it was declared an
    /// attacker (`GameEvent::Tapped::attacking`); `EventFilter::without` for "if it isn't
    /// being declared as an attacker".
    TappedAttacking,
    /// Rules 701.43d / 607.2h: the permanent was exerted as it attacked,
    /// paying the optional cost to attack of "you may exert this creature
    /// as it attacks" (`GameEvent::Exerted::as_it_attacks`), for the linked
    /// "when you do".
    ExertedAsItAttacks,
    /// Rule 119.4: the life lost (`GameEvent::LifeLost`) was paid.
    LifePaid,
    /// An attack (`GameEvent::Attacked`) included a creature attacking a
    /// player `Who` describes or a planeswalker that player controlled as
    /// it was declared (rules 508.1b, 506.2: "each opponent who attacked
    /// you or a planeswalker you control"); a battle doesn't count.
    AttackedPlayerOrTheirPlaneswalker(crate::ability::Who),
    /// An attack (`GameEvent::Attacked`) included a creature attacking a
    /// planeswalker or battle matching the filter (rule 508.1b: "whenever
    /// an opponent attacks a planeswalker you control with one or more
    /// creatures"), judged as it is now.
    AttackedObject(crate::target::ObjectFilter),
    /// A block (`GameEvent::Blocks`) was of an attacking creature matching
    /// the filter (rule 509.1g: "if it has been blocked"), judged as it is
    /// now or last existed.
    BlockedCreature(crate::target::ObjectFilter),
    /// Blocks (`GameEvent::Blocks`) by which an unblocked attacking creature
    /// matching the filter became blocked, by a creature or by an effect
    /// (rule 509.3c: "becomes blocked"), judged as it is now or last existed.
    /// Without an `Object` pattern (the blockers), the event is about each
    /// such attacker: with `Trigger::OneOrMore`, "whenever one or more
    /// [creatures] become blocked" (603.2c).
    BecameBlocked(crate::target::ObjectFilter),
    /// Blocks (`GameEvent::Blocks`) by which an attacking creature matching
    /// the filter became blocked by at least this many creatures, as
    /// blockers are declared or by an effect that adds one (rule 509.3e:
    /// "becomes blocked by two or more creatures"). A trigger event, judged
    /// by what blocks it as it happens; otherwise as `BecameBlocked`.
    BecameBlockedByAtLeast(crate::target::ObjectFilter, u32),
    /// An attack (`GameEvent::Attacked`): the attackers it's about (those
    /// the `Object` predicate matches, or any) were declared attacking a
    /// player this `PlayerRef` names, not a planeswalker or battle (rule
    /// 508.1b: "each player this creature attacked this turn").
    ObjectAttackedPlayer(crate::effect::PlayerRef),
    /// An attack (`GameEvent::Attacked`) is then about the attackers (those
    /// the `Object` predicate matches, or all) a requirement to attack (rule
    /// 508.1d) applied to as they were declared: "if that creature had to
    /// attack this combat". One on their controller ("must attack with at
    /// least one creature") isn't one on them.
    HadToAttack,
    /// An exploit (`GameEvent::Exploited`, rule 702.110b) of a creature
    /// matching this filter, judged as it last existed on the battlefield
    /// (603.10a): "exploits a nontoken creature".
    ExploitedCreature(crate::target::ObjectFilter),
    /// Rules 607.2a / 400.7: the spell cast or land played (`SpellCast`,
    /// `LandPlayed`) was a card exiled with the source as it left exile
    /// ("when you play a card exiled with this creature"), judged by the id
    /// it had in exile.
    PlayedExiledWithSource,
    /// Rules 601.3 / 305.1: the spell cast or land played (`SpellCast`,
    /// `LandPlayed`) was let be cast or played from where it was by the
    /// source's own static ability ("you may play a historic land ... from
    /// the top of your library. When you do, ..."), not by another
    /// permission.
    PlayedBySourcesPermission,
    /// The object moved while this player ("you" / an opponent) was
    /// activating a craft ability (rule 702.167a: "is exiled from the
    /// battlefield while you're activating a craft ability";
    /// `GameEvent::ZoneChange::crafting`).
    WhileCrafting(crate::ability::Who),
    /// The event is the Nth this turn that matches the rest of the filter
    /// and is about the same player ("your second card each turn", "the
    /// first time each turn", "your third spell each turn").
    Nth(u32),
    /// "One or more ... for the first time each turn" (rule 603.2c): the
    /// event belongs to the first group of simultaneous events this turn
    /// with one that matches the rest of the filter and is about the same
    /// player, so every event of that group matches ("whenever you discard
    /// one or more cards for the first time each turn, draw that many").
    /// Judged for the group being recorded; an event looked back at counts
    /// only if none before it matched.
    FirstGroupThisTurn,
    /// The event is the Nth this turn that matches the rest of the filter
    /// and is about the same object (rules 603.2, 700.1; 400.7: the same
    /// object, so not one that has changed zones since): "if it's the first
    /// time counters have been put on that creature this turn". Each event
    /// counts, so one instruction putting two kinds of counters on it is
    /// its first and second; for an event about several objects, each is
    /// judged on its own.
    NthAboutObject(u32),
    /// The event is the latest in the window that matches the rest of the
    /// filter, whoever it is about (rule 601.2i: "the spell most recently
    /// cast this turn").
    Latest,
    /// The permanent whose control changed was controlled before by "you" /
    /// an opponent (`GameEvent::ControlChanged`: "gains control of a
    /// permanent from you", rule 613.1b).
    PreviousController(crate::ability::Who),
    /// Rule 603.2: a triggered ability that triggered did so because of an
    /// event of this kind, which (with `about_source`) was about the
    /// ability's own source: "a creature you control attacking causes a
    /// triggered ability of that creature to trigger".
    CausedBy { kind: EventKind, about_source: bool },
    /// A spell cast was cast paying this alternative cost (rule 118.9;
    /// 702.185c: "a spell was warped this turn" is a spell cast for its
    /// warp cost), or a permanent was sacrificed to pay it (702.119c: "when
    /// you sacrifice this creature while casting a spell with emerge").
    AlternativeCostPaid(crate::action::AlternativeCost),
    /// A permanent that entered entered face down (rules 708.3, 603.6a;
    /// `GameEvent::Entered`): "a permanent entered the battlefield face
    /// down under your control this turn", even one turned face up since.
    EnteredFaceDown,
    /// A permanent that entered was put onto the battlefield by "you" / an
    /// opponent / any player (rules 302.2, 116.2a, 608.2c;
    /// `GameEvent::Entered`), whoever's control it entered under; the player
    /// who put it is the extra player ("that player", target 1). Written with
    /// `EventFilter::puts_onto_battlefield`.
    PutBy(crate::ability::Who),
    /// Rule 700.14: casting the spell, its caster expended N: the mana
    /// they spent to cast spells this turn was less than N before paying
    /// its cost and at least N after (`GameEvent::SpellCast`'s
    /// `mana_spent`). The total only grows, so it happens once a turn.
    Expend(u32),
    /// Rules 504.1 / 121.1: the first card its player drew in a draw step
    /// of theirs ("except the first card you draw during each of your draw
    /// steps").
    FirstInDrawStep,
    /// Rule 709.5h: the door unlocked (`GameEvent::DoorUnlocked`) is this
    /// half of the permanent.
    Door(crate::card::SplitHalf),
    /// Rule 709.5h: "this door": the door unlocked is the half the asking
    /// ability is printed on. `CardDefinition::room` turns it into
    /// `Door(..)` for each half's abilities; it matches nothing elsewhere.
    ThisDoor,
    /// Rule 115.1: the spell cast or the ability activated
    /// (`GameEvent::SpellCast`, `GameEvent::AbilityActivated`) targets, as
    /// its targets were chosen, at least one object matching `objects`
    /// and/or at least one player `players` describes ("whenever you
    /// activate an ability that targets a creature or player"). Each target
    /// is judged as it is now (or as it last existed). Mana abilities have
    /// no targets (605.1a).
    Targets {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        objects: Option<ObjectFilter>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        players: Option<Who>,
    },
    /// Rules 120.3 / 603.10a: the damage dealt (`GameEvent::DamageDealt`)
    /// was dealt to a creature and equals its toughness, as it is now or,
    /// once it has left the battlefield, as it last existed ("deals damage
    /// to a creature equal to that creature's toughness").
    AmountEqualsToughness,
    /// Rule 202.3: the mana value of the object the event is about is at
    /// most that of the event's source, each as it is now or as it last
    /// existed ("becomes attached to a permanent with mana value less than
    /// or equal to that Aura's mana value").
    ManaValueAtMostSources,
    /// Rule 115.1: the object the event is about (the one dealt damage, for
    /// `GameEvent::DamageDealt`) is one of the targets of the event's
    /// source, a spell or ability, as its targets were chosen ("a spell
    /// that targets only a single creature deals damage to that
    /// creature").
    ObjectIsSourceTarget,
    /// Rule 701.44a: the card the permanent explored (`GameEvent::Explored`)
    /// was a land card (`true`: "explores a land card") or a nonland card
    /// (`false`); neither when the library was empty.
    ExploredLand(bool),
    /// Rules 601.2i / 702.40a: the event happened this turn before the
    /// spell these objects name became cast ("each other spell that was
    /// cast before it this turn", "you've cast before it this turn"): not
    /// one cast after it, in response, however late the count is taken.
    /// Matches nothing if that spell wasn't cast in the window.
    CastBefore(crate::effect::Objects),
    /// Rule 500.7: the turn that began (`GameEvent::TurnBegan`) was an
    /// extra turn ("if you haven't begun an extra turn this game").
    ExtraTurn,
    /// Rule 608.2n: a zone change of a spell as it finished resolving
    /// (`GameEvent::ZoneChange::resolved`).
    Resolved,
    /// Rule 701.21a: a zone change that was a sacrifice
    /// (`GameEvent::ZoneChange::sacrificed`): "if it wasn't sacrificed".
    BySacrifice,
    /// Rule 701.25a: the card was put into the graveyard by surveilling
    /// ("cards in your graveyard you've surveilled this turn").
    BySurveil,
    /// The event doesn't match this predicate: "leaves the battlefield
    /// without dying" is a move from the battlefield `Not` to a graveyard
    /// (rule 700.4: dying is being put into a graveyard from the
    /// battlefield), one pattern, so a "one or more" ability triggers once
    /// for creatures that went to different zones at the same time (603.2c).
    Not(Box<EventPredicate>),
}

/// A pattern over events: the kind of event and conditions on it (rule
/// 603.2: a trigger event; also what history queries count).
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
pub struct EventFilter {
    pub kind: EventKind,
    /// All of these hold.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub when: Vec<EventPredicate>,
}

/// Which turn's events a history query looks at.
#[derive(
    Copy,
    Clone,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum Window {
    /// This turn, up to now.
    ThisTurn,
    /// The previous turn ("last turn").
    LastTurn,
    /// This step, up to now: the events since the current step began (rule
    /// 500.1: a turn's steps; "the first card you draw in each of your draw
    /// steps").
    ThisStep,
    /// Rules 608.2c / 608.2h: the events since the resolving spell or
    /// ability began to resolve: what its instructions did "this way"
    /// ("the number of cards they discarded this way", "each player who
    /// sacrificed a permanent this way", "if you return four or more
    /// nontoken permanents you control this way"). Nothing outside a
    /// resolution.
    ThisResolution,
    /// Rule 608.2c: the events since the current pass of the process an
    /// `Effect::RepeatWhile` repeats began ("repeat this process until no
    /// one pays life": whether anyone paid this time). Nothing outside one.
    ThisProcess,
    /// "Your last turn": the most recent turn of "you" that has ended (rule
    /// 500.1: each player takes turns; in a two-player game it isn't the
    /// previous turn during your own).
    YourLastTurn,
    /// "During its controller's last turn", for what happened to an object
    /// (`ObjectFilter::events_during`): the most recent turn that has
    /// ended of the player who controls the object now (rule 500.1).
    /// Anywhere else, "your last turn".
    ItsControllersLastTurn,
    /// "During their last turn", of "that player" (`PlayerRef::ThatPlayer`:
    /// "if a player attacked you during their last turn", with
    /// `Condition::ForAnyPlayer`): the most recent turn of that player that
    /// has ended (rule 500.1). With no such player, "your last turn".
    ThatPlayersLastTurn,
    /// "Since your last turn": every event since the most recent turn of
    /// "you" ended — the turns after it (an opponent's, extra turns
    /// included) and this turn so far (rule 500.1: players take turns; rule
    /// 500.7: extra turns). Before "you" took a turn, since the game began.
    SinceYourLastTurn,
    /// This combat, up to now: the events since the current combat phase
    /// began (rule 506.1: its beginning of combat step; the whole turn if a
    /// position began in the middle of combat), for "if it attacked or
    /// blocked this combat".
    ThisCombat,
    /// "During your last combat" (rules 506.1, 500.8): the events of the
    /// most recent combat phase of a turn of "yours" that has ended: during
    /// a combat phase of yours, the one before it, an earlier one of the
    /// same turn included. A turn without a combat phase isn't counted.
    YourLastCombat,
    /// "Since your last upkeep" / "since the beginning of your last upkeep"
    /// (rule 503.1: the upkeep step): every event since the most recent of
    /// "your" upkeep steps began, or, during that upkeep itself, since the
    /// one before it ("at the beginning of your upkeep, if this came under
    /// your control since the beginning of your last upkeep", 702.30a).
    /// Before "you" had an upkeep, since the game began (the turns kept).
    SinceYourLastUpkeep,
    /// This game, up to now (rule 500.7: "if you haven't begun an extra
    /// turn this game"). Only the kinds of event kept for the whole game
    /// ([`EventKind::kept_all_game`], and damage dealt and upkeeps when a card
    /// in the game asks: `CardTable::asks_damage_this_game`,
    /// `CardTable::asks_upkeeps_this_game`) are seen before last turn; the rest
    /// are kept for two turns like every other window's.
    ThisGame,
}

/// Rule 700.1: the events of this turn and the previous one, oldest first.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct History {
    pub this_turn: crate::this_turn::ThisTurn,
    /// Shared, since it doesn't change until the next turn begins.
    pub last_turn: Arc<Vec<GameEvent>>,
    /// Each player's most recent turn that has ended, for `YourLastTurn`
    /// (shared with `last_turn` while that's the same turn).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub last_turn_of: Vec<(crate::ids::PlayerId, Arc<Vec<GameEvent>>)>,
    /// For each player, the events of the turns that ended since that
    /// player's most recent turn ended (all of them before the player's
    /// first turn), for `SinceYourLastTurn` with this turn's after them. A
    /// player without an entry (a state saved before this was kept) reads
    /// `last_turn` instead.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub since_turn_of: Vec<(crate::ids::PlayerId, Arc<Vec<GameEvent>>)>,
    /// Rule 603.2c: the events happening now belong to this group; events
    /// that happen at the same time (one instruction of a resolving spell
    /// or ability, one cost, one check of state-based actions, one
    /// turn-based action) share it, so a "whenever one or more ..."
    /// ability triggers once for them (`Trigger::OneOrMore`).
    #[serde(default)]
    pub group: u32,
    /// Where this group's events begin in `this_turn` (rule 603.10a: a
    /// permanent that left the battlefield earlier in the same group still
    /// sees the others leave).
    #[serde(default)]
    pub group_start: u32,
    /// The events of the turns before last turn whose kind is kept for the
    /// whole game ([`EventKind::kept_all_game`]), oldest first, for
    /// `Window::ThisGame`.
    #[serde(default, skip_serializing_if = "is_empty_shared")]
    pub earlier_turns: Arc<Vec<GameEvent>>,
    /// For each player whose most recent turn had no combat phase, the
    /// events of the last one they had, for `Window::YourLastCombat`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub last_combat_of: Vec<(crate::ids::PlayerId, Arc<Vec<GameEvent>>)>,
}

fn is_empty_shared(events: &Arc<Vec<GameEvent>>) -> bool {
    events.is_empty()
}

impl EventKind {
    /// Whether events of this kind are kept for the whole game, for
    /// `Window::ThisGame` (every other kind is kept for this turn and the
    /// last): only those a game-long question asks about, so a saved state
    /// doesn't grow with the game.
    pub fn kept_all_game(self) -> bool {
        // Rule 500.7: "if you haven't begun an extra turn this game";
        // 903.8: "for each time you've cast your commander from the command
        // zone this game";
        // 601.2i: "if you've cast another spell named [this] this game"
        // (each judged by its record of the spell as cast).
        matches!(self, EventKind::TurnBegan | EventKind::SpellCast)
    }
}

impl Window {
    /// The serde default for fields added after data was written.
    pub fn this_turn() -> Window {
        Window::ThisTurn
    }
    pub fn is_this_turn(&self) -> bool {
        *self == Window::ThisTurn
    }
}

impl History {
    /// The window's events, `you` being the player asking.
    pub fn window(
        &self,
        window: Window,
        you: crate::ids::PlayerId,
    ) -> std::borrow::Cow<'_, [GameEvent]> {
        use std::borrow::Cow;
        Cow::Borrowed(match window {
            Window::ThisTurn => &self.this_turn,
            Window::LastTurn => &self.last_turn,
            Window::YourLastTurn | Window::ItsControllersLastTurn | Window::ThatPlayersLastTurn => {
                self.last_turn_of
                    .iter()
                    .find(|(p, _)| *p == you)
                    .map_or(&[], |(_, events)| events.as_slice())
            }
            Window::SinceYourLastTurn => {
                let before = self
                    .since_turn_of
                    .iter()
                    .find(|(p, _)| *p == you)
                    .map_or(&self.last_turn, |(_, events)| events);
                if before.is_empty() {
                    &self.this_turn
                } else {
                    let mut all = Vec::with_capacity(before.len() + self.this_turn.len());
                    all.extend(before.iter().cloned());
                    all.extend(self.this_turn.iter().cloned());
                    return Cow::Owned(all);
                }
            }
            Window::ThisStep => {
                let start = self
                    .this_turn
                    .iter()
                    .rposition(|e| matches!(e, GameEvent::StepBegan { .. }))
                    .unwrap_or(0);
                &self.this_turn[start..]
            }
            Window::ThisCombat => {
                let start = self
                    .this_turn
                    .iter()
                    .rposition(|e| {
                        matches!(
                            e,
                            GameEvent::StepBegan {
                                step: Step::BeginningOfCombat,
                                ..
                            }
                        )
                    })
                    .unwrap_or(0);
                &self.this_turn[start..]
            }
            Window::ThisGame => {
                let mut all = Vec::with_capacity(
                    self.earlier_turns.len() + self.last_turn.len() + self.this_turn.len(),
                );
                all.extend(self.earlier_turns.iter().cloned());
                all.extend(self.last_turn.iter().cloned());
                all.extend(self.this_turn.iter().cloned());
                return Cow::Owned(all);
            }
            Window::SinceYourLastUpkeep => return self.since_last_upkeep(you),
            Window::YourLastCombat => ended_combat(&self.this_turn, you, true)
                .or_else(|| {
                    let (_, turn) = self.last_turn_of.iter().find(|(p, _)| *p == you)?;
                    ended_combat(turn, you, false)
                })
                .or_else(|| {
                    let (_, combat) = self.last_combat_of.iter().find(|(p, _)| *p == you)?;
                    Some(combat.as_slice())
                })
                .unwrap_or(&[]),
            // Known only to the resolution (`engine::history`).
            Window::ThisResolution | Window::ThisProcess => &[],
        })
    }

    /// `Window::SinceYourLastUpkeep` (rule 503.1).
    fn since_last_upkeep(&self, you: crate::ids::PlayerId) -> std::borrow::Cow<'_, [GameEvent]> {
        use std::borrow::Cow;
        let your_upkeep = |e: &GameEvent| matches!(e, GameEvent::StepBegan { step: Step::Upkeep, player } if *player == you);
        let step_began = |e: &GameEvent| matches!(e, GameEvent::StepBegan { .. });
        // This turn's upkeep of yours, unless it's the step now (then the
        // one before it is "your last upkeep").
        if let Some(i) = self.this_turn.iter().rposition(your_upkeep)
            && self.this_turn.iter().rposition(step_began) != Some(i)
        {
            return Cow::Borrowed(&self.this_turn[i..]);
        }
        // Your previous turn's upkeep onward, the turns since, this turn.
        let last: &[GameEvent] = self
            .last_turn_of
            .iter()
            .find(|(p, _)| *p == you)
            .map_or(&[], |(_, events)| events.as_slice());
        let from = last.iter().rposition(your_upkeep).unwrap_or(0);
        let between = self
            .since_turn_of
            .iter()
            .find(|(p, _)| *p == you)
            .map_or(&self.last_turn, |(_, events)| events);
        let mut all: Vec<GameEvent> = last[from..].to_vec();
        // `between` is `last_turn` itself when no record is kept for you
        // (a state saved before it was): don't count that turn twice.
        if !std::ptr::eq(last.as_ptr(), between.as_ptr()) {
            all.extend(between.iter().cloned());
        }
        all.extend(self.this_turn.iter().cloned());
        Cow::Owned(all)
    }
}

/// Rules 506.1 / 500.8: the last combat phase of `you` that has ended among
/// the events of a turn, `ongoing` if that turn isn't over: a combat phase
/// no later phase has followed is then still going on.
pub(crate) fn ended_combat(
    turn: &[GameEvent],
    you: crate::ids::PlayerId,
    ongoing: bool,
) -> Option<&[GameEvent]> {
    let begins = |e: &GameEvent| matches!(e, GameEvent::StepBegan { step: Step::BeginningOfCombat, player } if *player == you);
    let next_phase = |from: usize| {
        turn[from + 1..]
            .iter()
            .position(|e| matches!(e, GameEvent::StepBegan { step, .. } if step.begins_phase()))
            .map(|i| from + 1 + i)
    };
    let last = turn.iter().rposition(begins)?;
    match next_phase(last) {
        Some(end) => Some(&turn[last..end]),
        None if !ongoing => Some(&turn[last..]),
        None => {
            let before = turn[..last].iter().rposition(begins)?;
            Some(&turn[before..next_phase(before).unwrap_or(last)])
        }
    }
}

impl EventFilter {
    /// Any event of this kind.
    pub fn new(kind: EventKind) -> Self {
        EventFilter { kind, when: vec![] }
    }

    /// Adds a condition.
    pub fn with(mut self, predicate: EventPredicate) -> Self {
        self.when.push(predicate);
        self
    }

    /// The player it's about is "you" / an opponent / anyone.
    pub fn by(self, who: Who) -> Self {
        self.with(EventPredicate::Player(who))
    }

    /// The object it's about matches.
    pub fn object(self, filter: ObjectFilter) -> Self {
        self.with(EventPredicate::Object(filter))
    }

    /// Its source matches.
    pub fn source(self, filter: ObjectFilter) -> Self {
        self.with(EventPredicate::Source(filter))
    }

    pub fn from(self, zone: FilterZone) -> Self {
        self.with(EventPredicate::From(zone))
    }

    pub fn to(self, zone: FilterZone) -> Self {
        self.with(EventPredicate::To(zone))
    }

    pub fn nth(self, n: u32) -> Self {
        self.with(EventPredicate::Nth(n))
    }

    /// Only the latest such event ("the spell most recently cast").
    pub fn latest(self) -> Self {
        self.with(EventPredicate::Latest)
    }

    /// The object predicate, if any.
    pub fn object_filter(&self) -> Option<&ObjectFilter> {
        self.when.iter().find_map(|p| match p {
            EventPredicate::Object(f) => Some(f),
            _ => None,
        })
    }

    /// Rules 700.4 / 603.6c: "[filter] dies": put into a graveyard from the
    /// battlefield, judged as it last existed there (603.10a).
    pub fn dies(what: ObjectFilter) -> Self {
        EventFilter::new(EventKind::ZoneChange)
            .from(FilterZone::Battlefield)
            .to(FilterZone::Graveyard)
            .object(what)
    }

    /// Rules 603.6c / 603.10a: a leaves-the-battlefield trigger condition (a
    /// move from the battlefield, or a sacrifice), which looks back in time.
    /// "Put into a graveyard from anywhere" isn't one, even for a permanent.
    pub fn is_leaves_the_battlefield(&self) -> bool {
        self.kind == EventKind::Sacrificed
            || (self.kind == EventKind::ZoneChange
                && self
                    .when
                    .iter()
                    .any(|p| matches!(p, EventPredicate::From(FilterZone::Battlefield))))
    }

    /// Rule 603.10a: a zone-change trigger condition that looks back in
    /// time: a leaves-the-battlefield one, one about cards leaving a
    /// graveyard, or one about cards being put into a hand or library
    /// ("whenever one or more cards are put into a library from anywhere").
    pub fn looks_back(&self) -> bool {
        self.is_leaves_the_battlefield()
            || (self.kind == EventKind::ZoneChange
                && self.when.iter().any(|p| {
                    matches!(
                        p,
                        EventPredicate::From(FilterZone::Graveyard)
                            | EventPredicate::To(FilterZone::Hand | FilterZone::Library)
                    )
                }))
    }

    /// Rule 603.10d: a trigger condition about a player losing control of
    /// a permanent ("an opponent gains control of a permanent from you"),
    /// which looks back in time. "When you gain control of this from another
    /// player" is about its new controller gaining it, so it doesn't.
    pub fn is_losing_control(&self) -> bool {
        self.kind == EventKind::ControlChanged
            && self
                .when
                .iter()
                .any(|p| matches!(p, EventPredicate::PreviousController(_)))
            && !self.when.contains(&EventPredicate::Player(Who::You))
    }

    /// Rule 603.6c: "[filter] leaves the battlefield".
    pub fn leaves_battlefield(what: ObjectFilter) -> Self {
        EventFilter::new(EventKind::ZoneChange)
            .from(FilterZone::Battlefield)
            .object(what)
    }

    /// Rules 603.6c / 700.4: "[filter] leaves the battlefield without
    /// dying": a move from the battlefield to any zone but a graveyard.
    pub fn leaves_battlefield_without_dying(what: ObjectFilter) -> Self {
        EventFilter::leaves_battlefield(what).without(EventPredicate::To(FilterZone::Graveyard))
    }

    /// Adds a condition that must not hold (`EventPredicate::Not`).
    pub fn without(self, predicate: EventPredicate) -> Self {
        self.with(EventPredicate::Not(Box::new(predicate)))
    }

    /// Rule 603.6a: "[filter] enters".
    pub fn enters(what: ObjectFilter) -> Self {
        EventFilter::new(EventKind::Entered).object(what)
    }

    /// "Whenever [who] puts [a permanent] onto the battlefield" (rules 302.2,
    /// 116.2a, 608.2c): the extra player, "that player", is who put it.
    pub fn puts_onto_battlefield(who: Who, what: ObjectFilter) -> Self {
        EventFilter::enters(what).with(EventPredicate::PutBy(who))
    }

    /// "Whenever [who] gains control of a permanent [from whom]" (rule
    /// 613.1b): `GameEvent::ControlChanged`.
    pub fn gains_control(who: Who, from: Who) -> Self {
        EventFilter::new(EventKind::ControlChanged)
            .by(who)
            .with(EventPredicate::PreviousController(from))
    }

    /// "[who] flip(s) one or more coins" (rule 705.2).
    pub fn flipped_coins(who: Who) -> Self {
        EventFilter::new(EventKind::CoinsFlipped).by(who)
    }

    /// "[who] discard(s) one or more cards at random, select(s) one or more
    /// targets at random, [or] choose(s) one or more modes at random"
    /// (`GameEvent::ChoseAtRandom`).
    pub fn chose_at_random(who: Who) -> Self {
        EventFilter::new(EventKind::ChoseAtRandom).by(who)
    }

    /// "A spell or ability caused one or more players to guess or to group
    /// cards or permanents into a pile" (rule 700.3): one event for each
    /// spell or ability.
    pub fn guessed_or_made_piles() -> Self {
        EventFilter::new(EventKind::GuessedOrMadePiles)
    }

    /// "Whenever [who] win(s) a coin flip" (`won`) / "lose(s) a coin flip"
    /// (rule 705.2: the flipper called it).
    pub fn won_flip(who: Who, won: bool) -> Self {
        EventFilter::new(EventKind::CoinsFlipped)
            .by(who)
            .with(EventPredicate::FlipWon(won))
    }

    /// "[who] cast(s) a [filter] spell" (rule 601.2i).
    pub fn cast(who: Who, spell: ObjectFilter) -> Self {
        EventFilter::new(EventKind::SpellCast).by(who).object(spell)
    }

    /// "[who] copies a [filter] spell" (rule 707.10).
    pub fn copied(who: Who, spell: ObjectFilter) -> Self {
        EventFilter::new(EventKind::SpellCopied)
            .by(who)
            .object(spell)
    }

    /// "[who] gain(s) life" (rule 119.9).
    pub fn life_gained(who: Who) -> Self {
        EventFilter::new(EventKind::LifeGained).by(who)
    }

    /// "[who] lose(s) life" (rule 119.3).
    pub fn life_lost(who: Who) -> Self {
        EventFilter::new(EventKind::LifeLost).by(who)
    }

    /// Rule 700.11: "[who] descend(s)": a permanent card was put into their
    /// graveyard from anywhere.
    pub fn descended(who: Who) -> Self {
        EventFilter::new(EventKind::Descended).by(who)
    }

    /// "[who] draw(s) a card" (rule 121.1).
    pub fn drew(who: Who) -> Self {
        EventFilter::new(EventKind::Drew).by(who)
    }

    /// "[who] discard(s) a card" (rule 701.9).
    pub fn discarded(who: Who) -> Self {
        EventFilter::new(EventKind::Discarded).by(who)
    }

    /// "[who] mill(s) [a card]" (rule 701.17a), the card judged where it
    /// went.
    pub fn milled(who: Who, card: ObjectFilter) -> Self {
        EventFilter::new(EventKind::Milled).by(who).object(card)
    }

    /// "[who] mill(s) one or more [cards]" (rule 701.17a): once for each
    /// instruction to mill, however many of `cards` it milled.
    pub fn mills_one_or_more(who: Who, cards: ObjectFilter) -> Self {
        EventFilter::new(EventKind::FinishedMilling)
            .by(who)
            .with(EventPredicate::ObjectsAtLeast {
                filter: cards,
                n: 1,
            })
    }

    /// "[who] scr(y/ies)" (rule 701.22d).
    pub fn scried(who: Who) -> Self {
        EventFilter::new(EventKind::Scried).by(who)
    }

    /// "[who] choose(s) to put one or more cards on the bottom of [their]
    /// library while scrying" (rule 701.22a).
    pub fn scried_to_bottom(who: Who) -> Self {
        EventFilter::new(EventKind::ScriedToBottom).by(who)
    }

    /// "[who] surveil(s)" (rule 701.25d).
    pub fn surveilled(who: Who) -> Self {
        EventFilter::new(EventKind::Surveilled).by(who)
    }

    /// "[who] proliferate(s)" (rule 701.34a).
    pub fn proliferated(who: Who) -> Self {
        EventFilter::new(EventKind::Proliferated).by(who)
    }

    /// "[who] [bend](s)" (rules 701.65b, 701.66b, 701.67c, 702.189b).
    pub fn bent(who: Who, bending: Bending) -> Self {
        EventFilter::new(EventKind::Bent)
            .by(who)
            .with(EventPredicate::Bending(bending))
    }

    /// "[who] attack(s)" (rule 508.1: declared at least one attacker).
    pub fn attacked(who: Who) -> Self {
        EventFilter::new(EventKind::Attacked).by(who)
    }

    /// "[who] is/are dealt [combat / noncombat] damage" (rule 120.2): each
    /// source's damage (`GameEvent::DamageDealt`), for "a source deals
    /// damage to [who]" triggers, conditions and counts; a trigger on being
    /// dealt damage, once for damage dealt at the same time, is
    /// `Trigger::player_dealt_damage`.
    pub fn player_dealt_damage(who: Who, combat: Option<bool>) -> Self {
        let f = EventFilter::new(EventKind::DamageDealt).by(who);
        match combat {
            Some(c) => f.with(EventPredicate::Combat(c)),
            None => f,
        }
    }
}

/// `GameEvent::Tapped::paid_for`, or a save's `for_teamwork` flag (`true`:
/// teamwork).
fn paid_for_or_saved_teamwork_flag<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<crate::ability::TapCost>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Saved {
        Flag(bool),
        Cost(Option<crate::ability::TapCost>),
    }
    Ok(match Saved::deserialize(d)? {
        Saved::Flag(true) => Some(crate::ability::TapCost::Teamwork),
        Saved::Flag(false) => None,
        Saved::Cost(cost) => cost,
    })
}

fn keyword_or_saved_exhaust_flag<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<crate::ability::ActivatedKeyword>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Saved {
        Flag(bool),
        Keyword(Option<crate::ability::ActivatedKeyword>),
    }
    Ok(match Saved::deserialize(d)? {
        Saved::Flag(true) => Some(crate::ability::ActivatedKeyword::Exhaust),
        Saved::Flag(false) => None,
        Saved::Keyword(k) => k,
    })
}

pub(crate) fn is_zero_usize(n: &usize) -> bool {
    *n == 0
}

pub(crate) fn is_zero_i32(n: &i32) -> bool {
    *n == 0
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}
