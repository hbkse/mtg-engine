//! Abilities (rule 113): keywords, activated, triggered, static and spell
//! abilities. Rule 113.2: an ability can affect its own object, others, or
//! players; 113.2d: it generates one-shot effects or continuous effects
//! (some of them replacement or prevention effects, `StaticAbility::Replace`
//! and `StaticAbility::Prevent`).
//!
//! Rules embodied here:
//! - 113.1: an ability is a characteristic of an object (113.1a), something
//!   a player has (113.1b, the "you have ..." statics), or an activated or
//!   triggered ability on the stack (113.1c, `StackEntry`).
//! - 113.3a: a spell ability is the text of an instant or sorcery, followed as
//!   instructions when it resolves (`SpellAbility`).
//! - 113.3b / 602.1 / 602.1a: an activated ability is "[Cost]: [Effect]", paid
//!   by whoever activates it (`ActivatedAbility`).
//! - 113.3c / 603.1: a triggered ability is a trigger condition and an effect
//!   (`TriggeredAbility`); 603.4: with an optional intervening "if".
//! - 113.3d / 604.1 / 604.2: static abilities are statements that are simply
//!   true while the permanent is on the battlefield (`StaticAbility`);
//!   603.6d / 614.1c-d: "enters tapped" and "enters with counters" are static
//!   abilities that work as replacement effects.
//! - 113.4 / 605.1a: a mana ability is an activated ability with no target that
//!   could add mana (`mana_ability`); 605.5a: an ability with a target is never
//!   a mana ability, and 605.5b: a spell never is.
//! - 702.1 / 702.1a: keyword abilities stand for longer rules text (`Keyword`);
//!   the engine implements each keyword where its rule says: deathtouch 702.2,
//!   defender 702.3, double strike 702.4, first strike 702.7, flash 702.8,
//!   flying 702.9, haste 702.10, hexproof 702.11, indestructible 702.12,
//!   lifelink 702.15, reach 702.17, trample 702.19, vigilance 702.20, menace
//!   702.111, kicker 702.33, intimidate 702.13, landwalk 702.14, shroud
//!   702.18, fear 702.36. Rules 702.2f, 702.3c, 702.4e, 702.7d, 702.8b,
//!   702.9c, 702.10d, 702.11h, 702.12c, 702.13c, 702.14e, 702.15f, 702.17c,
//!   702.18b, 702.19g, 702.20c, 702.36c, 702.51d, 702.66c, 702.80d, 702.126c,
//!   702.90f, 702.111c:
//!   multiple instances of
//!   these keywords are redundant, which is why `has_keyword` is a yes/no
//!   question. 702.2a, 702.3a, 702.4a, 702.7a, 702.10a, 702.11a, 702.12a,
//!   702.15a, 702.17a, 702.19a, 702.20a, 702.80a, 702.90a: these are static
//!   abilities;
//!   702.9a, 702.13a, 702.14b, 702.36a, 702.111a: flying, intimidate,
//!   landwalk, fear and menace are evasion abilities (checked as blockers
//!   are declared, rule 509.1b). Keywords with builders or variants of
//!   their own: 702.21 ward, 702.29 cycling (702.29b: the ability exists in
//!   every zone, it's just activated from the hand; 702.29f: typecycling is
//!   cycling), 702.34 flashback, 702.41 affinity, 702.73 changeling, 702.79
//!   persist, 702.80 wither, 702.90 infect, 702.93 undying, 702.108 prowess
//!   (702.108b: each instance is its own triggered ability), 702.122 crew,
//!   702.170 plot, 702.177 exhaust (`Ability::exhaust`), 702.61 split
//!   second.
//! - 118.1: a cost is what must be paid to take an action (`Cost`); 118.8 /
//!   118.8b / 118.8d: kicker is an optional additional cost that doesn't change
//!   the mana cost (`Ability::Kicker`).

mod activated;
mod builders;
mod costs;
mod keywords;
mod replacements;
mod restrictions;
mod statics;
mod triggers;

use crate::effect::{Amount, Condition, Effect};
use crate::mana::ManaCost;
use crate::target::{ObjectFilter, TargetSpec};
pub use activated::{ActivatedAbility, ActivatedKeyword, Activator, ManaReduction};
pub use costs::{Cost, TapCost};
pub(crate) use costs::{graveyard_destination, is_graveyard_destination};
pub use keywords::{EvokeCost, Keyword, KeywordAbility, KeywordCost, ReplicateCost, SuspendCost};
use keywords::{bestow_or_mana, keyword_cost_or_mana};
pub use replacements::{
    CopyCountersIf, CopyExceptions, DamageRecipient, EnterChoiceKind, Instead, PreventionAmount,
    ProposedEvent,
};
pub use restrictions::{Evasion, Restriction};
use serde::{Deserialize, Serialize};
pub(crate) use statics::AsksStatic;
pub use statics::StaticAbility;
use statics::static_or_saved;
pub(crate) use triggers::CausedAction;
use triggers::cause_or_entering;
pub use triggers::{Causes, Trigger, TriggeredAbility};

/// `true`, as a serde default.
fn yes() -> bool {
    true
}

fn one() -> u32 {
    1
}

fn is_one(n: &u32) -> bool {
    *n == 1
}

fn is_yes(b: &bool) -> bool {
    *b
}

/// Which player an event is about, relative to the ability's controller.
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
#[walk(node = who)]
pub enum Who {
    You,
    Opponent,
    Any,
    /// "Target player" of the spell or ability granting this ability to a
    /// player (`Effect::GrantPlayerAbilities`, rule 115.1: the target chosen
    /// for it), by its index among the targets; bound to `Player` as the
    /// ability is granted, and matching no one unbound.
    TargetPlayer(usize),
    /// A specific player (a `TargetPlayer` once bound).
    Player(crate::ids::PlayerId),
    /// "Enchanted player" (rules 303.4e, 702.5d): the player the ability's
    /// source, an Aura with enchant player, is attached to; read as the
    /// source is now (`Who::for_source`), matching no one while it's
    /// attached to no player.
    EnchantedPlayer,
}

impl Who {
    /// This `Who` for an ability of `source`: "enchanted player" bound to
    /// the player `source` is attached to (rule 303.4e), if any; every
    /// other `Who` as it is.
    pub(crate) fn for_source(
        self,
        s: &crate::state::GameState,
        source: crate::ids::ObjectId,
    ) -> Who {
        match self {
            Who::EnchantedPlayer => s
                .object(source)
                .and_then(|o| o.attached_to_player)
                .map_or(Who::EnchantedPlayer, Who::Player),
            other => other,
        }
    }
}

impl Who {
    /// The serde default for fields added after data was written.
    pub fn any() -> Who {
        Who::Any
    }
    pub fn is_any(&self) -> bool {
        *self == Who::Any
    }
    /// The serde default for "you" fields added after data was written.
    pub fn you() -> Who {
        Who::You
    }
    pub fn is_you(&self) -> bool {
        *self == Who::You
    }
}

/// Rule 113.6: the zone a triggered ability functions from.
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
pub enum FunctionsIn {
    /// Rule 113.6: a permanent's ability (the default).
    #[default]
    Battlefield,
    /// Rule 113.6b: while the card is in its owner's graveyard.
    Graveyard,
    /// Rule 113.6b: while the card is face up in exile.
    Exile,
    /// Rule 113.6b: while the card is in the command zone ("if this card is
    /// in the command zone").
    Command,
    /// Rule 113.6b: in the command zone and on the battlefield both ("if
    /// [this] is in the command zone or on the battlefield", the ability
    /// word eminence, 207.2c).
    CommandOrBattlefield,
}

impl FunctionsIn {
    pub fn is_battlefield(&self) -> bool {
        *self == FunctionsIn::Battlefield
    }

    /// Rule 113.6b: whether the ability functions in `zone` (one zone).
    pub fn covers(self, zone: FunctionsIn) -> bool {
        self == zone
            || (self == FunctionsIn::CommandOrBattlefield
                && matches!(zone, FunctionsIn::Command | FunctionsIn::Battlefield))
    }
}

/// `TriggeredAbility::functions_in`, or a save's `from_graveyard` flag
/// (`true`: the graveyard).
fn functions_in_or_saved_flag<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<FunctionsIn, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Saved {
        Flag(bool),
        Zone(FunctionsIn),
    }
    Ok(match Saved::deserialize(d)? {
        Saved::Flag(true) => FunctionsIn::Graveyard,
        Saved::Flag(false) => FunctionsIn::Battlefield,
        Saved::Zone(z) => z,
    })
}

/// Static abilities (rule 604) the engine understands. Filters are
/// evaluated for the source's controller with the source as "this";
/// `ObjectFilter::attached_self()` means the source itself.
#[allow(clippy::large_enum_variant)]
/// `StaticAbility::IfCommander`: what's said of a commander.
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
pub enum CommanderText {
    /// "Equipped creature has protection from each color that's not in your
    /// commander's color identity". Rule 903.4f: that part of the ability
    /// does nothing without a commander (no protection ability at all).
    ProtectionFromOtherColors,
    /// "Rather than pay {2} for each previous time you've cast this spell
    /// from the command zone this game, pay 2 life that many times": of the
    /// additional cost rule 903.8 gives a commander's spell, which no other
    /// spell has.
    TaxPaidWithLife,
    /// "If [this] is your commander, choose a color before the game begins.
    /// [This] is the chosen color" (rule 903.4b): the color it has printed,
    /// when it isn't a commander.
    ChosenColor,
}

/// One mode of a modal spell (rule 700.2).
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
pub struct SpellMode {
    pub targets: Vec<TargetSpec>,
    pub effect: Effect,
    /// Rule 700.2h: a cost listed before the mode's effect: an additional
    /// cost paid as the spell is cast if this mode is chosen (601.2b,
    /// 601.2f-h; tiered, 702.183a).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost: Option<ManaCost>,
    /// Rules 700.2i / 107.18: the pawprint symbols ({P}) listed for this
    /// mode, counted against the spell's `pawprint_budget`; 0 for a
    /// bulleted mode.
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub pawprints: u32,
}

fn next_upkeep() -> crate::state::DelayedAt {
    crate::state::DelayedAt::NextUpkeep
}

fn is_zero_u32(n: &u32) -> bool {
    *n == 0
}

impl SpellMode {
    /// A mode with these targets and this effect, and no cost of its own.
    pub fn new(targets: Vec<TargetSpec>, effect: Effect) -> SpellMode {
        SpellMode {
            // Rule 601.2c: a target after "up to N target ...".
            targets: TargetSpec::places(targets),
            effect,
            cost: None,
            pawprints: 0,
        }
    }
}

impl SpellAbility {
    /// The text of an instant or sorcery that isn't modal: these targets
    /// and this effect (rule 113.3a).
    pub fn new(targets: Vec<TargetSpec>, effect: Effect) -> SpellAbility {
        SpellAbility {
            // Rule 601.2c: a target after "up to N target ...".
            targets: TargetSpec::places(targets),
            effect,
            modes: vec![],
            choose: 0,
            choose_x: false,
            same_mode_repeatable: false,
            choose_min: None,
            choose_more_if: None,
            choose_more_min: None,
            modes_chosen_by_opponent: false,
            pawprint_budget: None,
        }
    }

    /// A modal spell's text: its modes, one of which is chosen (rule
    /// 700.2a) unless the other fields say otherwise.
    pub fn modal(modes: Vec<SpellMode>) -> SpellAbility {
        SpellAbility {
            modes,
            ..SpellAbility::new(vec![], Effect::Sequence(vec![]))
        }
    }
}

/// The text of an instant or sorcery (rule 113.3a). A modal spell
/// ("Choose one —", rule 700.2) lists its modes instead.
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
pub struct SpellAbility {
    pub targets: Vec<TargetSpec>,
    pub effect: Effect,
    pub modes: Vec<SpellMode>,
    /// Rule 700.2d: how many modes are chosen ("Choose two —"); 0 or 1
    /// means one.
    #[serde(default)]
    pub choose: u32,
    /// Rules 700.2d / 107.3a: "Choose X —": as many modes (`CastSpell.modes`)
    /// as the X chosen for the spell, none for 0. `choose` and `choose_min`
    /// don't apply.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub choose_x: bool,
    /// Rule 700.2d: "You may choose the same mode more than once."
    #[serde(default)]
    pub same_mode_repeatable: bool,
    /// Rule 700.2d: the fewest modes that may be chosen when that's fewer
    /// than `choose` ("choose one or both": 1 of 2; "choose up to four": 1
    /// of 4); `None` means exactly `choose`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub choose_min: Option<u32>,
    /// Rule 700.2d: "Choose one. If [condition], choose [both / N]
    /// instead": when the condition holds as the spell is cast (judged with
    /// the choices made while proposing it: X, kicker, 601.2b), exactly this
    /// many modes are chosen rather than `choose`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub choose_more_if: Option<(crate::effect::Condition, u32)>,
    /// Rule 700.2d: with `choose_more_if`, the fewest modes chosen when its
    /// condition holds, when that's fewer than its number ("choose one or
    /// more instead": 1); `None` means exactly that many.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub choose_more_min: Option<u32>,
    /// Rule 700.2e: "An opponent chooses one —": the caster's opponent
    /// chooses the mode as the spell is cast (`Decision::ChooseSpellMode`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub modes_chosen_by_opponent: bool,
    /// Rule 700.2i: "Choose up to N {P} worth of modes": any number of
    /// modes (`CastSpell.modes`, none included, 107.1c) whose pawprints
    /// (`SpellMode::pawprints`) total at most N, each repeatable as
    /// `same_mode_repeatable` allows (700.2d). `choose` and `choose_min`
    /// don't apply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pawprint_budget: Option<u32>,
}

/// What `StaticAbility::EntersOnlyIf` asks for.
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
pub enum EntryAction {
    /// Sacrifice permanents (rule 701.21).
    Sacrifice,
    /// Discard cards from hand (rule 701.9).
    Discard,
    /// Exile cards from its controller's graveyard (rule 701.13): exactly
    /// that many ("if you can't", none are).
    ExileFromGraveyard,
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
#[walk(node = ability)]
pub enum Ability {
    Keyword(Keyword),
    /// Kicker [cost] (rule 702.33).
    Kicker(ManaCost),
    /// Multikicker [cost] (rule 702.33c): a kicker cost that may be paid
    /// any number of times (`AdditionalCost::Kicker { times }`).
    Multikicker(ManaCost),
    /// Replicate [cost] (rule 702.56a): an optional additional cost paid any
    /// number of times (`AdditionalCost::Replicate`), the spell copied once
    /// for each time (`mechanics::replicate`).
    Replicate(ReplicateCost),
    /// "As an additional cost to cast this spell, you may pay [cost] any
    /// number of times" (rule 118.8), chosen with
    /// `AdditionalCost::Repeatable`; how many times is
    /// `Quantity::TimesPaid` (`mechanics::repeatable_cost`).
    RepeatableAdditionalCost(ManaCost),
    /// Squad [costs] (rule 702.157a): an additional cost that may be paid
    /// any number of times, one of the spell's `AdditionalCost::Repeatable`
    /// costs. Written with `CardDefinition::squad`, which also adds its
    /// "when this creature enters" triggered ability (`mechanics::squad`).
    Squad(Vec<Cost>),
    /// Buyback [costs] (rule 702.27a): an optional additional cost
    /// (`AdditionalCost::Buyback`); paid, the spell goes to its owner's hand
    /// as it resolves (`mechanics::buyback`).
    Buyback(Vec<Cost>),
    /// Splice onto [quality] [costs] (rule 702.47a): this card in hand may be
    /// revealed as its owner casts a spell matching `onto`
    /// (`AdditionalCost::Splice`), which then has this card's text for these
    /// additional costs (`mechanics::splice`).
    Splice {
        onto: ObjectFilter,
        costs: Vec<Cost>,
    },
    /// Rules 702.47a / 702.47c: text a spell has from the card called `name`
    /// spliced onto it, for the splice cost `costs`; gone once the spell
    /// leaves the stack (702.47e). Never printed on a card.
    Spliced {
        name: String,
        costs: Vec<Cost>,
        text: Box<SpellAbility>,
    },
    /// Entwine [costs] (rule 702.42a): all of the modal spell's modes may be
    /// chosen, for these additional costs (`mechanics::entwine`).
    Entwine(Vec<Cost>),
    /// "[Quality] offering" (rule 702.48a): a permanent matching this may be
    /// sacrificed as an additional cost (`AdditionalCost::Offering`), which
    /// reduces the total cost by its mana cost and lets the spell be cast
    /// any time an instant could be (`mechanics::offering`).
    Offering(ObjectFilter),
    /// "Kicker—[costs]" (rule 702.33a) with a cost that isn't only mana
    /// ("Kicker—Sacrifice an artifact or creature"): chosen like any kicker
    /// (`AdditionalCost::Kicker` / `KickerAt`), the objects its costs need
    /// named in the payment like any additional cost's.
    KickerCost(Vec<Cost>),
    /// Offspring [cost] (rule 702.175a): "You may pay an additional [cost]
    /// as you cast this spell", chosen in the payment with
    /// `AdditionalCost::Offspring` (its position among the card's offspring
    /// abilities, 702.175b). Written with `CardDefinition::offspring`, which
    /// also adds its "when this permanent enters, if its offspring cost was
    /// paid" triggered ability.
    Offspring(ManaCost),
    Activated(ActivatedAbility),
    Triggered(TriggeredAbility),
    Static(#[serde(deserialize_with = "static_or_saved")] StaticAbility),
    Spell(SpellAbility),
    /// "Enchant [filter]" (rule 702.5a): what this Aura can target and enchant.
    Enchant(ObjectFilter),
    /// "Enchant player" / "Enchant opponent" (rule 702.5d): the Aura
    /// targets and is attached to a player matching the filter, never a
    /// permanent.
    EnchantPlayer(crate::target::ControllerFilter),
    /// "Equip [cost]" (rule 702.6a): attach to target creature you control,
    /// as a sorcery.
    Equip(ManaCost),
    /// "As an additional cost to cast this spell, [cost]" (rule 118.8).
    AdditionalCost(Cost),
    /// Flashback [cost] (rule 702.34a): may be cast from the graveyard for
    /// this cost, and is exiled if it would leave the stack.
    Flashback(KeywordCost),
    /// The part of a flashback cost that isn't mana ("Flashback—{1}{R},
    /// Discard a card", rule 702.34a: the flashback cost is [cost], which
    /// may include other costs): paid only when the spell is cast with
    /// flashback, named in the payment like an additional cost.
    FlashbackAdditionalCost(Cost),
    /// Miracle [cost] (rule 702.94a): its owner may reveal it as they draw
    /// it as the first card of a turn, and then cast it for this cost
    /// (`crate::mechanics::miracle`). (Saved before it could be granted
    /// with a derived cost, it was the mana cost alone.)
    Miracle(#[serde(deserialize_with = "keyword_cost_or_mana")] KeywordCost),
    /// Madness [cost] (rule 702.35a): discarded from a hand, it's
    /// discarded into exile, and its owner may cast it for this cost as the
    /// trigger that follows resolves, or else puts it into their graveyard
    /// (`crate::mechanics::madness`). The cost may be derived ("its madness
    /// cost is equal to its mana cost", granted, 613.1f).
    Madness(#[serde(deserialize_with = "keyword_cost_or_mana")] KeywordCost),
    /// The part of a madness cost that isn't mana ("Madness—{2}{B}, Pay 8
    /// life", rule 702.35a), of the `Madness` before it: paid only when the
    /// spell is cast for that cost, named in the payment like an additional
    /// cost. `CardDefinition::with_madness_costs` builds both.
    MadnessAdditionalCost(Cost),
    /// Affinity for [filter] (rule 702.41a): costs {1} less per matching
    /// permanent you control.
    Affinity(ObjectFilter),
    /// "This spell costs {amount} less to cast for each [filter]" /
    /// "if [condition]".
    CostsLess {
        amount: u32,
        per: Option<ObjectFilter>,
        condition: Option<Condition>,
    },
    /// Hexproof from [quality] (rule 702.11d): can't be targeted by opponents'
    /// spells and abilities whose source matches the filter ("hexproof from
    /// each [characteristic]" is one filter matching any of them, 702.11g).
    HexproofFrom(ObjectFilter),
    /// "Hexproof from activated and triggered abilities" (rule 702.11d):
    /// can't be targeted by abilities opponents control, whatever their
    /// source; their spells can target it.
    HexproofFromAbilities,
    /// "This spell costs {X} less to cast, where X is [amount]" (118.7a).
    CostsLessBy(Amount),
    /// "This spell costs {1} more to cast for each [target beyond the
    /// first]" (rule 601.2f: a cost increase, determined with the chosen
    /// targets): that much generic mana.
    CostsMoreBy(Amount),
    /// "This spell costs [mana symbols] less to cast [for each ...]": the
    /// symbols `times` times over (rules 118.7a-d).
    CostsLessMana {
        mana: ManaCost,
        times: Amount,
    },
    /// "This spell costs [mana symbols] more to cast for each [target
    /// beyond the first]" (rule 601.2f: a cost increase, colored symbols
    /// included, determined with the chosen targets): the symbols `times`
    /// times over (none when `times` is 0 or less).
    CostsMoreMana {
        mana: ManaCost,
        times: Amount,
    },
    /// "You may pay [cost] rather than pay this spell's mana cost [if ...]"
    /// (rule 118.9): chosen with `AlternativeCost::Printed`.
    AlternativeCost {
        cost: ManaCost,
        condition: Option<Condition>,
        /// The parts of the alternative cost that aren't mana (rule 118.9:
        /// "pay 6 life and sacrifice three black creatures", "tap four
        /// untapped creatures you control with flying"), named in the
        /// payment like any additional cost's and paid only with it.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        additional: Vec<Cost>,
        /// "Spend only mana produced by [sources] to cast it this way"
        /// (rules 118.9, 601.2h): the mana paying the spell cast for this
        /// cost comes only from sources matching the filter (each judged as
        /// it is, or as it last existed: a Treasure sacrificed for the
        /// mana, 608.2h).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        spend_only_mana_from: Option<ObjectFilter>,
    },
    /// "You may cast this spell as though it had flash if you pay [cost]
    /// more to cast it": chosen with `AdditionalCost::FlashSurcharge`.
    FlashIfPaying(ManaCost),
    /// "Spend only [colors] mana on X" (rules 107.3, 601.2h): what the X in
    /// this spell's cost, or in its kicker cost, is paid with. How much of a
    /// color was: `Quantity::ManaOfTypeSpentOnX`.
    SpendOnlyColorOnX(crate::mana::XMana),
    /// "Spend only mana produced by [sources] to cast this spell" (rules
    /// 106.6, 601.2h): however it's cast, the mana paying its total cost
    /// comes only from sources matching the filter (each judged as it is,
    /// or as it last existed, 608.2h).
    SpendOnlyManaFrom(ObjectFilter),
    /// Protection from [quality] (rule 702.16): sources matching the filter
    /// can't damage, enchant/equip, block or target this object. One filter
    /// also expresses "protection from each [set of qualities]", which
    /// behaves as a separate protection from each (702.16i).
    ProtectionFrom(ObjectFilter),
    /// Protection from [quality] granted by an effect that "doesn't remove"
    /// the Auras matching `keeps` (rule 702.16n): those Auras stay attached
    /// despite it (state-based actions ignore this protection for them).
    /// "This Aura" (`ObjectFilter::attached_self`) is the one granting it.
    /// Otherwise it's `ProtectionFrom`.
    ProtectionKeepingAuras {
        from: ObjectFilter,
        keeps: ObjectFilter,
    },
    /// Protection from [quality] granted by an Aura whose effect "doesn't
    /// remove [permanents] that are already attached to it" (rule 702.16p):
    /// the Auras and Equipment matching `keeps` that were attached to the
    /// creature when the effect started to apply to it, the granting Aura
    /// among them (`GameObject::already_attached`), stay attached despite
    /// it; others can't become attached. `keeps` is judged for the granting
    /// Aura: "you control" is its controller's. Otherwise it's
    /// `ProtectionFrom`.
    ProtectionKeepingAttached {
        from: ObjectFilter,
        keeps: ObjectFilter,
        /// Engine-internal: the Aura that grants it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        granter: Option<crate::ids::ObjectId>,
    },
    /// "You may cast this card from your graveyard by [costs] in addition
    /// to paying its other costs" (rule 601.3: an effect allowing it to be
    /// cast from another zone, 118.8: with additional costs), e.g.
    /// "removing N counters from among creatures you control"
    /// (`Cost::RemoveCountersFrom`) or "discarding a card"
    /// (`Cost::DiscardCard`). The costs are paid only when it's cast from
    /// the graveyard.
    CastFromGraveyardWithCosts(Vec<Cost>),
    /// "You may cast this card from your graveyard if [condition]" (rule
    /// 601.3: an effect allowing it to be cast from another zone, while the
    /// condition holds as it's cast), judged for its caster with this card
    /// as the source.
    CastFromGraveyardIf(Condition),
    /// "You may cast this card from your graveyard / from exile" (rules
    /// 601.3, 113.6f: the ability functions in that zone): its owner may
    /// cast it from there, following the normal timing rules and paying
    /// its costs. Only `FilterZone::Graveyard` (its owner's),
    /// `FilterZone::Exile` (face up) and `FilterZone::Command` mean anything;
    /// a card that may be cast from several has one for each. Written with `Ability::may_cast_this_from`.
    MayCastThisFrom(crate::target::FilterZone),
    /// "You may cast this spell as though it had flash if [condition]"
    /// (rule 601.3d), judged with the choices made while proposing it:
    /// X, and its targets ("if it targets a permanent you control" is
    /// `Condition::Matches` of `Objects::Target(0)`).
    FlashIf(Condition),
    /// "Cast this spell only [condition]" (rule 604.6: a static ability
    /// that works in any zone the card could be cast from), e.g. "only
    /// during combat before blockers are declared" (506.8).
    CastOnly(Condition),
    /// Plot [cost] (rule 702.170a): from hand, exile it and pay the cost as
    /// a special action (`GameAction::Plot`); cast it free on a later turn.
    /// Granted by a static ability, the cost may be "equal to its mana
    /// cost" (`KeywordCost::ItsManaCost`, 613.1f; 118.6: unpayable without
    /// one).
    Plot(KeywordCost),
    /// Warp [cost] (rule 702.185a): may be cast from hand for this cost
    /// (`AlternativeCost::Warp`); `additional` is the part of the warp cost
    /// that isn't mana ("Warp—{B}, Pay 2 life"), paid only with it. The
    /// permanent is exiled at the next end step and may be cast from exile
    /// later (`mechanics::warp`).
    Warp {
        cost: ManaCost,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        additional: Vec<Cost>,
    },
    /// Blitz [cost] (rule 702.152a): may be cast for this cost
    /// (`AlternativeCost::Blitz`); `additional` is the part of the blitz
    /// cost that isn't mana ("Blitz—{2}{B}{B}, Pay 2 life"), paid only with
    /// it. Written with `CardDefinition::blitz`, which adds the static
    /// ability giving haste and "when this creature dies, draw a card"
    /// (`mechanics::blitz`).
    Blitz {
        #[serde(deserialize_with = "keyword_cost_or_mana")]
        cost: KeywordCost,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        additional: Vec<Cost>,
    },
    /// Freerunning [cost] (rule 702.173a): may be cast for this cost
    /// (`AlternativeCost::Freerunning`) if an Assassin creature you
    /// controlled dealt combat damage to a player this turn; `additional`
    /// is the part of the cost that isn't mana ("Freerunning—Return a blue
    /// creature you control to its owner's hand"), paid only with it
    /// (`mechanics::freerunning`).
    Freerunning {
        cost: ManaCost,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        additional: Vec<Cost>,
    },
    /// Dash [cost] (rule 702.109a): may be cast from hand for this cost
    /// (`AlternativeCost::Dash`). Written with `CardDefinition::dash`,
    /// which adds the static ability giving haste (`mechanics::dash`).
    Dash(ManaCost),
    /// Mayhem [cost] (rule 702.187b): cast from the graveyard for this cost
    /// (`AlternativeCost::Mayhem`) if discarded this turn; `None` is
    /// "Mayhem" without a cost (702.187c): the card may be played from the
    /// graveyard if discarded this turn (`mechanics::mayhem`).
    Mayhem(Option<KeywordCost>),
    /// Harmonize [cost] (rule 702.180a): cast from its owner's graveyard
    /// for this cost (`AlternativeCost::Harmonize`), tapping up to one
    /// untapped creature its caster controls (`AdditionalCost::Harmonize`)
    /// to reduce the total cost by generic mana equal to its power; exiled
    /// whenever it would leave the stack (`mechanics::harmonize`).
    Harmonize(KeywordCost),
    /// Beam me up [cost] (rule 702.196a): cast from its owner's graveyard
    /// as an instant or sorcery for this cost (`AlternativeCost::BeamMeUp`)
    /// by also returning a creature its caster controls to its owner's
    /// hand (`AdditionalCost::Return`); exiled whenever it would leave the
    /// stack (`mechanics::beam_me_up`). `cant_return`: the permanents that
    /// can't be beamed up to cast a spell this way (702.196b; "Scotty can't
    /// be beamed up to cast a spell this way" is
    /// `ObjectFilter::permanent().granting_source()`), bound to
    /// `granted_by`, the object whose static ability granted it (201.5a).
    BeamMeUp {
        cost: KeywordCost,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cant_return: Option<ObjectFilter>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        granted_by: Option<crate::ids::ObjectId>,
    },
    /// Companion—[condition] (rule 702.139a): functions outside the game;
    /// revealed before the game if the starting deck meets the condition,
    /// then put into hand for {3} as a special action (116.2g,
    /// `mechanics::companion`). It does nothing in the game.
    Companion(crate::mechanics::companion::CompanionCondition),
    /// Escape—[cost] (rule 702.138a): cast from its owner's graveyard for
    /// this cost (`AlternativeCost::Escape`); `additional` is the part that
    /// isn't mana ("Exile four other cards from your graveyard"), paid only
    /// with it. The card isn't exiled as it leaves the stack; the spell and
    /// the permanent it becomes "escaped" (702.138b, `mechanics::escape`).
    Escape {
        cost: KeywordCost,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        additional: Vec<Cost>,
    },
    /// Disturb [cost] (rule 702.146a): on a transforming card's front face,
    /// cast transformed from its owner's graveyard for this cost
    /// (`AlternativeCost::Disturb`, `mechanics::disturb`).
    Disturb(KeywordCost),
    /// More Than Meets the Eye [cost] (rule 702.162a): on a double-faced
    /// card's front face, cast converted for this cost
    /// (`AlternativeCost::MoreThanMeetsTheEye`,
    /// `mechanics::more_than_meets_the_eye`).
    MoreThanMeetsTheEye(ManaCost),
    /// Cleave [cost] (rule 702.148a): cast for this cost, the spell has
    /// `cleaved`, its text without the bracketed words (702.148b;
    /// `AlternativeCost::Cleave`, `mechanics::cleave`). Written with
    /// `CardDefinition::with_cleave`.
    Cleave {
        cost: crate::mana::ManaCost,
        cleaved: Box<crate::card::CardDefinition>,
    },
    /// Overload [cost] (rule 702.96a): cast for this cost, the spell has
    /// `overloaded`, its text with "each" for "target" and no targets
    /// (702.96b-c; `AlternativeCost::Overload`, `mechanics::overload`).
    /// Written with `CardDefinition::with_overload`.
    Overload {
        cost: crate::mana::ManaCost,
        overloaded: Box<crate::card::CardDefinition>,
    },
    /// Foretell [cost] (rule 702.143a): from hand, pay {2} and exile it
    /// face down any time you have priority during your turn
    /// (`GameAction::Foretell`); cast it after that turn for this cost
    /// (`AlternativeCost::Foretell`, `mechanics::foretell`).
    /// (Saved before it could be granted with a derived cost, it was the
    /// mana cost alone.)
    Foretell(#[serde(deserialize_with = "keyword_cost_or_mana")] KeywordCost),
    /// Suspend (rule 702.62a): the keyword's first ability, the static
    /// ability letting its owner exile it from hand with N time counters by
    /// paying [cost] (`GameAction::Suspend`, a special action, 116.2f). It
    /// marks the card as having suspend (702.62b). `None` is suspend gained
    /// by a card in exile ("it gains suspend"), with no hand ability. The
    /// keyword's two triggered abilities are separate abilities, added with
    /// it by `CardDefinition::suspend` (`mechanics::suspend`).
    Suspend(Option<SuspendCost>),
    /// "You may cast this card from your graveyard using its [keyword]
    /// ability" (rule 601.3: an effect allowing it to be cast from another
    /// zone): the keyword's alternative cost may be used from the graveyard
    /// too (702.185a for warp).
    CastFromGraveyardUsing(crate::action::AlternativeCost),
    /// "Equip [quality] creature [cost]" (rule 702.6c): an equip ability
    /// whose target must also match the filter.
    EquipQuality {
        cost: ManaCost,
        filter: ObjectFilter,
    },
    /// "Equip planeswalker [cost]" (rule 702.6e): "[Cost]: Attach this
    /// permanent to target planeswalker you control as though that
    /// planeswalker were a creature. Activate only as a sorcery."
    EquipPlaneswalker(ManaCost),
    /// "Equip [cost]. This ability costs {1} less to activate for each
    /// [amount]" (rules 702.6a, 602.2b / 601.2f: the total cost is
    /// determined after targets are chosen, 118.7a: a reduction applies to
    /// the generic part): `less` is computed with the chosen creature as
    /// target 0.
    EquipCostsLess {
        cost: ManaCost,
        less: Amount,
    },
    /// Casualty N (rule 702.153a): "As an additional cost to cast this
    /// spell, you may sacrifice a creature with power N or greater" (named
    /// in the payment, `AdditionalCost::Casualty`) and "When you cast this
    /// spell, if a casualty cost was paid for it, copy it"
    /// (`mechanics::casualty`).
    Casualty(u32),
    /// Casualty X (rules 702.153a, 107.3a: X is chosen as the spell is
    /// cast, the action's X, and the creature sacrificed has power X or
    /// greater), whose copy has the exceptions `except` (707.9b: "the copy
    /// isn't legendary") and, with `starting_loyalty_x`, starting loyalty X
    /// (306.5b). Written with `Ability::casualty_x` (`mechanics::casualty`).
    CasualtyX {
        except: CopyExceptions,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        starting_loyalty_x: bool,
    },
    /// Teamwork N (rule 702.194a): "As an additional cost to cast this
    /// spell, you may tap any number of creatures you control with total
    /// power N or more" (`AdditionalCost::Teamwork`); whether it was cast
    /// using teamwork is `Condition::CastUsingTeamwork` (`mechanics::teamwork`).
    Teamwork(u32),
    /// Station (rule 702.184a): "Tap another untapped creature you control:
    /// Put a number of charge counters on this permanent equal to the
    /// tapped creature's power. Activate only as a sorcery." A keyword that
    /// is an activated ability; it makes the card a station card (702.184b,
    /// 722; `mechanics::station`).
    Station,
    /// Reconfigure [cost] (rule 702.151a), which represents two activated
    /// abilities: "[Cost]: Attach this permanent to another target creature
    /// you control. Activate only as a sorcery" (`unattach: false`) and
    /// "[Cost]: Unattach this permanent. Activate only if this permanent is
    /// attached to a creature and only as a sorcery" (`unattach: true`). A
    /// card has both, added by `CardDefinition::with_reconfigure`; while
    /// attached it isn't a creature (702.151b; `mechanics::reconfigure`).
    /// `other`: the parts of its cost that aren't mana
    /// ("Reconfigure—Pay {2} or {E}{E}{E}", `with_reconfigure_costs`).
    Reconfigure {
        cost: ManaCost,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        other: Vec<Cost>,
        unattach: bool,
    },
    /// Embalm [cost] (rule 702.128a): "[Cost], Exile this card from your
    /// graveyard: Create a token that's a copy of this card, except it's
    /// white, it has no mana cost, and it's a Zombie in addition to its
    /// other types. Activate only as a sorcery." A keyword that is an
    /// activated ability (`mechanics::embalm`).
    Embalm(KeywordCost),
    /// Eternalize [cost] (rule 702.129a): "[Cost], Exile this card from
    /// your graveyard: Create a token that's a copy of this card, except
    /// it's black, it's 4/4, it has no mana cost, and it's a Zombie in
    /// addition to its other types. Activate only as a sorcery." A keyword
    /// that is an activated ability (`mechanics::eternalize`). `other`: the
    /// parts of its cost that aren't mana ("Eternalize—{2}{W}{W}, Discard
    /// a card"), with `text` its printed cost.
    Eternalize {
        cost: KeywordCost,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        other: Vec<Cost>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        text: Option<String>,
    },
    /// Encore [cost] (rule 702.141a): "[Cost], Exile this card from your
    /// graveyard: For each opponent, create a token that's a copy of this
    /// card that attacks that opponent this turn if able. The tokens gain
    /// haste. Sacrifice them at the beginning of the next end step. Activate
    /// only as a sorcery" (`mechanics::encore`).
    Encore(KeywordCost),
    /// Unearth [cost] (rule 702.84a): "[Cost]: Return this card from your
    /// graveyard to the battlefield. It gains haste. Exile it at the
    /// beginning of the next end step. If it would leave the battlefield,
    /// exile it instead of putting it anywhere else. Activate only as a
    /// sorcery." A keyword that is an activated ability
    /// (`mechanics::unearth`).
    Unearth(KeywordCost),
    /// "Unearth—[costs]" (rule 702.84a) with a cost that isn't only mana
    /// ("Unearth—Pay eight {E}").
    UnearthWith(Vec<Cost>),
    /// Scavenge [cost] (rule 702.97a): "[Cost], Exile this card from your
    /// graveyard: Put a number of +1/+1 counters equal to the power of the
    /// card you exiled on target creature. Activate only as a sorcery." A
    /// keyword that is an activated ability (`mechanics::scavenge`).
    Scavenge(KeywordCost),
    /// Craft with [materials] [cost] (rule 702.167a): "[Cost], Exile this
    /// permanent, Exile [materials] from among permanents you control
    /// and/or cards in your graveyard: Return this card to the battlefield
    /// transformed under its owner's control. Activate only as a sorcery."
    /// A keyword that is an activated ability (`mechanics::craft`).
    Craft(Box<crate::mechanics::craft::Craft>),
    /// Conspire (rule 702.78a): "As an additional cost to cast this spell,
    /// you may tap two untapped creatures you control that each share a
    /// color with it" (named in the payment, `AdditionalCost::Conspire`) and
    /// "When you cast this spell, if its conspire cost was paid, copy it"
    /// (`mechanics::conspire`).
    Conspire,
    /// "Equip—[costs]" (rule 702.6a) with a cost that isn't only mana
    /// ("Equip—Sacrifice another nonland permanent"): the activated ability
    /// it stands for, built by `Ability::equip_with` (`mechanics::equip`).
    EquipWith(ActivatedAbility),
    /// Cycling [cost] (rule 702.29a): "[Cost], Discard this card: Draw a
    /// card", activated only from the hand. With `typecycling` (702.29e),
    /// "[Type]cycling [cost]": search the library for a card of that
    /// subtype instead, reveal it, put it into your hand, then shuffle.
    Cycling {
        cost: ManaCost,
        typecycling: Option<String>,
        /// Rule 702.29a: the parts of a cycling cost that aren't mana
        /// ("Cycling—Pay 2 life", "Cycling—Sacrifice a land"), paid with
        /// the mana.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        other: Vec<Cost>,
        /// The keyword as printed when its cost isn't only mana
        /// ("Cycling—Pay 2 life.").
        #[serde(default, skip_serializing_if = "Option::is_none")]
        text: Option<String>,
    },
    /// Sneak [cost] (rule 702.190a): during your declare blockers step, it
    /// may be cast for this cost by also returning an unblocked attacker
    /// you control to its owner's hand (`AlternativeCost::Sneak`,
    /// `AdditionalCost::Return`); a permanent spell cast this way enters
    /// tapped and attacking (702.190b; `mechanics::sneak`).
    Sneak(ManaCost),
    /// "As an additional cost to cast this spell, you may [cost]" (rule
    /// 118.8b: an optional additional cost), paid when the payment says so
    /// (`AdditionalCost::OptionalCost`); "if this spell's additional cost
    /// was paid" is `Condition::AdditionalCostPaid`.
    OptionalAdditionalCost(Cost),
    /// Web-slinging [cost] (rule 702.188a): it may be cast for this cost by
    /// also returning a tapped creature you control to its owner's hand
    /// (`AlternativeCost::WebSlinging`, `AdditionalCost::Return`;
    /// `mechanics::web_slinging`).
    WebSlinging(ManaCost),
    /// Gift [a something] (rule 702.174a): as it's cast, its controller may
    /// promise the gift to an opponent (`AdditionalCost::Gift`); an
    /// instant's or sorcery's `effect` (the gift, for
    /// `PlayerRef::GiftRecipient`) then happens before its other
    /// instructions (702.174j). A permanent's is a triggered ability
    /// (`CardDefinition::gift`, `mechanics::gift`).
    Gift {
        gift: crate::mechanics::gift::Gift,
        effect: Box<Effect>,
    },
    /// Evoke [cost] (rule 702.74a): it may be cast for this cost
    /// (`AlternativeCost::Evoke`); its "when this permanent enters, if its
    /// evoke cost was paid, its controller sacrifices it" is a triggered
    /// ability `CardDefinition::evoke` / `evoke_with` adds with it
    /// (`mechanics::evoke`). (States saved when the cost was mana alone
    /// have the `ManaCost` here; it still loads.)
    Evoke(#[serde(deserialize_with = "crate::mechanics::evoke::cost_or_saved_mana")] EvokeCost),
    /// Escalate [cost] (rule 702.120a): for each mode chosen beyond the
    /// first, these costs are paid in addition (`mechanics::escalate`).
    Escalate(Vec<Cost>),
    /// Emerge [cost] (rule 702.119a), or "emerge from [quality]" (702.119b):
    /// it may be cast for this cost (`AlternativeCost::Emerge`) by also
    /// sacrificing a permanent matching `sacrifice` (a creature, for plain
    /// emerge; `AdditionalCost::Emerge`), the total cost reduced by generic
    /// mana equal to its mana value (`mechanics::emerge`). The cost may be
    /// "equal to its mana cost" (granted, `KeywordCost::ItsManaCost`).
    Emerge {
        #[serde(deserialize_with = "keyword_cost_or_mana")]
        cost: KeywordCost,
        sacrifice: crate::target::ObjectFilter,
    },
    /// Ninjutsu [cost] (rule 702.49a): an activated ability that functions
    /// only from the hand (`mechanics::ninjutsu`).
    Ninjutsu(ManaCost),
    /// Commander ninjutsu [cost] (rule 702.49d): ninjutsu that functions
    /// while the card is in the command zone too (`mechanics::ninjutsu`).
    CommanderNinjutsu(ManaCost),
    /// Impending N—[cost] (rule 702.176a): it may be cast for this cost
    /// (`AlternativeCost::Impending`); the abilities the keyword also
    /// represents (enters with N time counters, isn't a creature while it
    /// has one, removes one each end step) are added with it by
    /// `CardDefinition::impending` (`mechanics::impending`).
    Impending {
        count: u32,
        cost: ManaCost,
    },
    /// Bestow [cost] (rule 702.103a): it may be cast bestowed for this cost
    /// (`AlternativeCost::Bestow`), as an Aura spell with enchant creature
    /// (`mechanics::bestow`); `additional`: the parts of that cost that
    /// aren't mana ("Bestow—{R}, Collect evidence 6"), paid with it. (Saved
    /// before it had them, it was the mana cost alone.)
    #[serde(deserialize_with = "bestow_or_mana")]
    Bestow {
        cost: ManaCost,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        additional: Vec<Cost>,
    },
    /// Mutate [cost] (rule 702.140a): the card may be cast for this cost
    /// (`AlternativeCost::Mutate`), as a mutating creature spell that merges
    /// with its target (`mechanics::mutate`).
    Mutate(ManaCost),
    /// Morph [cost] (rule 702.37a) or, with `mega`, megamorph [cost]
    /// (702.37b): the card may be cast face down for {3}
    /// (`AlternativeCost::Morph`, 702.37c), and the face-down permanent
    /// turned face up for this cost (702.37e, `GameAction::TurnFaceUp`);
    /// megamorph puts a +1/+1 counter on it as it is
    /// (`mechanics::face_down`, `mechanics::morph`).
    Morph {
        cost: ManaCost,
        mega: bool,
        /// "Morph—Reveal a [filter] card in your hand" (rules 702.37a,
        /// 701.20a): the morph cost (beside `cost`'s mana) is revealing a
        /// matching card from its controller's hand, named in the face-up
        /// payment (`AdditionalCost::Reveal`); the card stays in hand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reveal: Option<ObjectFilter>,
        /// "Morph—[non-mana costs]" (rules 702.37a, 118.3: "Discard a
        /// card", "Return two Islands you control to their owner's hand"):
        /// paid beside `cost`'s mana, each part named in the face-up
        /// payment's `additional` as for an activated ability's costs.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        costs: Vec<Cost>,
    },
    /// Disguise [cost] (rule 702.168a): the card may be cast face down for
    /// {3} as a 2/2 with ward {2} (`AlternativeCost::Disguise`, 702.168b),
    /// and turned face up for this cost (702.168d, `mechanics::disguise`).
    Disguise(ManaCost),
    /// "Disguise [cost]. This cost is reduced by {1} for each [amount]"
    /// (rules 702.168a, 702.168d, 118.7a: the reduction takes generic mana
    /// only): a disguise ability whose cost is `cost` less `less` generic
    /// mana, `less` computed for the permanent's controller with it as
    /// "this" as the special action is taken.
    DisguiseCostsLess {
        cost: ManaCost,
        less: Amount,
    },
    /// Toxic N (rule 702.164a): a static ability; several instances add
    /// up to the creature's total toxic value (702.164b), which its combat
    /// damage to a player gives as poison counters (702.164c;
    /// `mechanics::toxic`).
    Toxic(u32),
    /// Landwalk keyed by a land filter (rules 702.14a, 702.14c): "nonbasic
    /// landwalk", "snow landwalk", "legendary landwalk": the creature can't
    /// be blocked as long as the defending player controls at least one
    /// land matching the filter (judged with the defending player as
    /// "you"). The five basic landwalks stay `Keyword`s
    /// (`Keyword::landwalk_type`). Built with `Ability::landwalk`
    /// (`mechanics::landwalk`).
    Landwalk(ObjectFilter),
    /// "Bands with other [quality]" (rule 702.22b), a special form of
    /// banding: "bands with other legendary creatures". Built with
    /// `Ability::bands_with_other` (`mechanics::banding`).
    BandsWithOther(ObjectFilter),
}

/// Which activated abilities an effect on "activated abilities" covers, by
/// their kind: whether they're mana abilities (rule 605.1a) or loyalty
/// abilities (606.3).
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
pub enum WhichAbilities {
    /// Every activated ability, mana abilities included.
    #[default]
    Included,
    /// "Unless they're mana abilities", "abilities that aren't mana
    /// abilities": only abilities that aren't.
    Excluded,
    /// "Mana abilities of [this]": only mana abilities.
    Only,
    /// "Loyalty abilities of [planeswalkers]" (rule 606.3: an ability with
    /// a loyalty symbol in its cost).
    Loyalty,
    /// "Abilities that aren't mana abilities or loyalty abilities" (rules
    /// 605.1a, 606.3).
    NeitherManaNorLoyalty,
    /// "Power-up abilities" (rule 702.193a).
    PowerUp,
    /// Cycling abilities, typecycling included ("players can't cycle
    /// cards", rules 702.29a, 702.29e-f).
    Cycling,
}

impl WhichAbilities {
    pub fn is_included(&self) -> bool {
        *self == WhichAbilities::Included
    }

    /// Whether `ability` is covered.
    pub fn covers(self, ability: &ActivatedAbility) -> bool {
        match self {
            WhichAbilities::Included => true,
            WhichAbilities::Excluded => !ability.mana_ability,
            WhichAbilities::Only => ability.mana_ability,
            WhichAbilities::Loyalty => ability.is_loyalty(),
            WhichAbilities::PowerUp => ability.power_up,
            WhichAbilities::Cycling => ability.cycling,
            WhichAbilities::NeitherManaNorLoyalty => {
                !ability.mana_ability && !WhichAbilities::Loyalty.covers(ability)
            }
        }
    }
}

/// `Cost::ReturnMatching`'s fields, or the filter alone it was before it had
/// a count (one permanent).
fn return_matching_or_filter<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<(ObjectFilter, u32), D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Saved {
        Fields { filter: ObjectFilter, count: u32 },
        Filter(ObjectFilter),
    }
    Ok(match Saved::deserialize(d)? {
        Saved::Fields { filter, count } => (filter, count),
        Saved::Filter(filter) => (filter, 1),
    })
}

/// Rules 106.6 / 118.9 / 601.2h: the only sources whose mana may pay for a
/// spell with these abilities as cast: its own "spend only mana produced
/// by [sources] to cast this spell", and, cast for its printed alternative
/// cost (`alternative`), that cost's "to cast it this way". With both, the
/// mana must come from sources matching both.
pub fn spend_only_mana_from(abilities: &[Ability], alternative: bool) -> Option<ObjectFilter> {
    let always = abilities.iter().find_map(|a| match a {
        Ability::SpendOnlyManaFrom(f) => Some(f.clone()),
        _ => None,
    });
    let this_way = if alternative {
        abilities.iter().find_map(|a| match a {
            Ability::AlternativeCost {
                spend_only_mana_from,
                ..
            } => spend_only_mana_from.clone(),
            _ => None,
        })
    } else {
        None
    };
    match (always, this_way) {
        (Some(mut a), Some(b)) => {
            a.all.extend(b.all);
            Some(a)
        }
        (a, b) => a.or(b),
    }
}
