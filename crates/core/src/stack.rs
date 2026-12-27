//! The stack (rule 405) and the spells and abilities on it.
//!
//! Rules embodied here: 405.1: a cast spell's card is on the stack, an
//! activated or triggered ability goes on the stack without a card (`StackSource`);
//! 405.2 / 405.5: the stack is ordered, last added resolves first
//! (`GameState::stack`, resolved from the end); 405.4: an ability on the stack
//! has the text of the ability that created it and nothing else (the copied
//! `effect`); 113.1c / 113.7 / 113.8: an ability on the stack is an object with
//! a source and a controller; 113.9: it isn't a spell and can't be countered by
//! "counter target spell" (only `StackSource::Spell` is targetable); 601.2c /
//! 602.2b: the chosen targets; 107.3 / 702.33d: the chosen X and kicks.

use crate::effect::Effect;
use crate::ids::{ObjectId, PlayerId};
use crate::target::{Target, TargetSpec};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub enum StackSource {
    /// A spell; the card object lives in the stack zone.
    Spell(ObjectId),
    /// An activated or triggered ability. `source` may have left the
    /// battlefield by resolution time; the effect is copied here so the
    /// ability resolves using last known information (rule 113.7a).
    Ability {
        /// The ability's source; `ObjectId::NONE` (0, never an object) for
        /// an ability with no source (rule 702.179d: a player's speed
        /// ability, controlled by `StackEntry::controller`).
        source: ObjectId,
        source_name: String,
        effect: Box<Effect>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct StackEntry {
    pub controller: PlayerId,
    pub source: StackSource,
    pub target_specs: Vec<TargetSpec>,
    /// The chosen targets, one per spec (fewer if "up to N" targets were
    /// left unchosen at the end).
    pub targets: Vec<Target>,
    /// Objects and players the ability refers to without targeting them
    /// (rule 115.10a): the triggering object and player, and the targets a
    /// delayed trigger was created with. The effect sees them at the
    /// indexes after the target specs.
    pub extra_targets: Vec<Target>,
    /// What the event a triggered ability triggered on was about.
    #[serde(default, skip_serializing_if = "crate::state::Roles::is_empty")]
    pub roles: crate::state::Roles,
    /// The value of X (rule 107.3); 107.3i: every X of the spell or ability
    /// has this one value.
    pub x: u32,
    /// Rule 702.33d: whether the kicker cost was paid, as a bit set of the
    /// kicker costs paid (702.33f: bit `i` for the `i`-th kicker listed);
    /// nonzero means kicked.
    pub kicked: u32,
    /// Rule 700.2a: the mode chosen for a modal spell.
    pub mode: Option<usize>,
    /// Rule 700.2d: the modes chosen for a spell that chooses several, in
    /// order; its targets are those of each mode in turn.
    #[serde(default)]
    pub modes: Vec<usize>,
    /// A number carried by the triggering event (`Amount::EventAmount`).
    pub event_amount: i32,
    /// The excess damage in the triggering event
    /// (`Amount::EventExcessDamage`, rule 120.10).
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
    /// Rules 702.34a / 702.180a: cast with flashback or its harmonize cost
    /// paid, so it's exiled instead of going anywhere else when it leaves
    /// the stack.
    pub flashback: bool,
    /// Permanents sacrificed to pay this ability's cost (now in graveyards).
    pub sacrificed_for_cost: Vec<ObjectId>,
    /// Which ability of the source this is (activated/triggered abilities).
    pub ability_index: Option<usize>,
    /// Which one, whatever other abilities the source gains or loses.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ability_identity: Option<crate::object::AbilityIdentity>,
    /// The ability's oracle text ("Prowess (Whenever you cast ...)"), for
    /// display. `None` for spells and for abilities without printed text
    /// (delayed triggers, tokens' abilities).
    #[serde(default)]
    pub text: Option<String>,
    /// For a delayed or reflexive triggered ability: what created it, whose
    /// words say what it does (`queries::printed`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_by: Option<Box<crate::state::CreatedBy>>,
    /// Rule 201.5a: for an ability another object granted, that object.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub granted_by: Option<ObjectId>,
    /// Stack entries one player put on the stack at the same time, in an
    /// order that player may choose: triggered abilities (rules 101.4 /
    /// 603.3b) and copies created together (rule 707.10d: "in the order of
    /// their controller's choice"). The name is kept for compatibility.
    /// The engine never asks for that order: it puts each player's
    /// simultaneous triggers on the stack in the order they triggered (APNAP
    /// between players, see `triggers::put_on_stack`), and copies in the
    /// order of their targets, and tags the entries of each such group of
    /// two or more with a shared batch number.
    ///
    /// Contract for clients: a marker is present only in the state returned
    /// by the `apply` call that finished putting that batch on the stack (it
    /// stays while triggers are still waiting to go on the stack, e.g. on a
    /// target choice). The next `apply`, whatever the action, clears every
    /// marker. So entries sharing a `trigger_batch` in a returned state are
    /// exactly the ones that may be reordered among themselves right now;
    /// `None` means the entry is not part of a reorderable group.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trigger_batch: Option<u32>,
    /// Rule 113.2 / 405.1: an activated or triggered ability on the stack is
    /// an object; this id lets spells target it ("counter target activated
    /// or triggered ability"). `None` for spells (their card is the object).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ability_id: Option<ObjectId>,
    /// A triggered ability (or a copy of one), as opposed to an activated
    /// one ("copy target triggered ability").
    #[serde(default)]
    pub triggered: bool,
    /// Rule 606.1: an activated ability with a loyalty symbol in its cost
    /// (or a copy of one).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub loyalty: bool,
    /// The types of mana spent on its activation cost (rule 607.2e: "note
    /// the type of mana spent to pay this activation cost").
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mana_spent: Vec<crate::mana::ManaType>,
    /// Rules 106.3 / 107.4h: the types of the mana among it that came from
    /// snow sources, so that it could have paid {S}.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mana_spent_snow: Vec<crate::mana::ManaType>,
    /// Rules 602.2b / 106.3: where the mana spent on its activation cost
    /// came from ("if mana from a Treasure was spent to activate this
    /// ability"), one entry per source. Empty for spells (theirs is on the
    /// spell, `GameObject::mana_spent_sources`), triggered abilities and
    /// copies.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mana_spent_sources: Vec<crate::object::ManaSpentFrom>,
    /// Rule 701.27g: for an ability of a permanent, how many times the
    /// permanent had transformed when the ability was put on the stack (for
    /// a delayed trigger, when that was created). `None` for spells.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_transformations: Option<u32>,
    /// Rule 400.7: for an ability, the object its source was as the ability
    /// was put on the stack ("this" for its effect): the source itself, or
    /// the new object it had already become (400.7e-f: a trigger on its
    /// moving, in a public zone; 400.7f: an Aura in its owner's graveyard;
    /// 400.7j: a move that paid the ability's cost), or its former id when
    /// it had become a new object the ability doesn't find. One it becomes
    /// later is a new object the ability doesn't find either. `None` for
    /// spells.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_found: Option<ObjectId>,
    /// Rule 113.6g: an ability that says "this ability can't be copied"
    /// (`ActivatedAbility::cant_be_copied`): effects copying it create no
    /// copy.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cant_be_copied: bool,
    /// Rule 702.165a: a backup ability (or a copy of one, 707.10): what it
    /// targets "becomes the target of a backup ability"
    /// (`GameEvent::Targeted::by_backup`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub backup: bool,
    /// Rules 603.10a / 115.7: for a triggered ability whose triggering
    /// object is a spell or ability ("whenever you cast a spell that
    /// targets ..."), the objects that spell or ability targeted when this
    /// ability triggered; "those creatures" / "that creature" are these,
    /// whatever happens to the spell or its targets afterwards.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub triggering_targets: Option<RecordedTargets>,
    /// Rule 611.2b: the "for as long as" durations of this ability's own
    /// instructions that have begun (their condition held as the ability was
    /// put on the stack or at a check since), by their position among the
    /// effect's `ForAsLongAs` instructions in order. Only a begun duration
    /// can end before the ability resolves; one that begins as an earlier
    /// instruction of the ability resolves ("put a counter on it ... for as
    /// long as it has a counter on it") hasn't ended.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub durations_begun: Vec<u32>,
}

/// The objects a spell or ability (`of`) targeted at one moment (rules
/// 115.1, 603.10a), as their ids then (they may since have left their zone,
/// 400.7: later effects use their last known information, 608.2h).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct RecordedTargets {
    pub of: ObjectId,
    pub targets: Vec<ObjectId>,
}

impl StackEntry {
    /// The object this entry belongs to: the spell card, or the ability's source.
    pub fn source_object(&self) -> ObjectId {
        match &self.source {
            StackSource::Spell(id) => *id,
            StackSource::Ability { source, .. } => *source,
        }
    }

    /// What targets with this entry's targets (rules 115.1a, 115.1c-d).
    pub fn targeted_by(&self) -> TargetedBy {
        match self.source {
            StackSource::Spell(_) => TargetedBy::Spell,
            _ if self.triggered => TargetedBy::TriggeredAbility,
            _ => TargetedBy::ActivatedAbility,
        }
    }

    /// Whether this is a spell (rule 112.1), not an ability (113.1c).
    pub fn is_spell(&self) -> bool {
        matches!(self.source, StackSource::Spell(_))
    }
}

/// What a target is chosen for (rules 115.1a, 115.1c-d): some effects stop
/// only one of them ("can't be the target of spells").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetedBy {
    Spell,
    ActivatedAbility,
    TriggeredAbility,
}

impl TargetedBy {
    pub fn is_spell(self) -> bool {
        self == TargetedBy::Spell
    }
}
