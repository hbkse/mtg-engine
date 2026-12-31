//! Game objects (rule 109): a card, token, spell or ability instance inside a
//! particular game.
//!
//! Rules embodied here:
//! - 109.1: an object here is a card, token, spell or permanent (abilities on
//!   the stack live in `StackEntry`); 109.4: only objects on the stack or the
//!   battlefield really have a controller, elsewhere `controller` equals the
//!   owner (108.4a); 110.2 / 111.2 / 112.2: the owner of a permanent, token or spell.
//! - 110.1: a permanent is a card or token on the battlefield; 110.5 / 110.5b:
//!   status (tapped/untapped) starts untapped, and (110.5a) isn't part of
//!   the characteristics in `card`; 110.5c: status persists until
//!   something changes it.
//! - 120.3e / 120.6 / 302.7: damage dealt to a creature is marked on it until
//!   cleanup (`damage`); 702.2b: damage from a deathtouch source is remembered
//!   until state-based actions are checked (`deathtouch_damage`).
//! - 122.1 / 122.6: counters on an object (`counters`); 122.1a: +1/+1 counters
//!   modify power and toughness (applied in `GameState::power`); 122.1e:
//!   loyalty counters are a planeswalker's loyalty.
//! - 302.6: continuous control since the start of the turn ("summoning
//!   sickness", `summoning_sick`).
//! - 508.1c / 508.1k / 509.1g: what a creature is attacking and which attackers
//!   it is blocking; 509.1h: an attacker stays blocked.
//! - 613.7d: an object gets a timestamp when it enters a zone.
//! - 702.33d: whether a permanent came from a kicked spell.
//! - 712.6c-e: `card` is the face of a double-faced permanent or spell
//!   that's up (`crate::mechanics::double_faced`).
//! - 716.3d: a card exiled "on an adventure" (`on_adventure`).
//! - 702.185b: a warped card in exile (`warped_turn`); 701.65a: an airbent
//!   card (`airbent`); 702.143c: a foretold card (`foretold_turn`).
//! - 723.3a: the prepared designation (`prepared`), a marker rules and
//!   effects can identify; 701.60b: suspected (`suspected`), 701.64b:
//!   harnessed (`harnessed`), 702.112b: renowned (`renowned`), 701.37b: monstrous (`monstrous`), 720.3b:
//!   solved (`solved`), 702.171b:
//!   saddled (`saddled`), designations that aren't abilities nor copiable
//!   values.

use crate::card::CardDefinition;
use crate::ids::{ObjectId, PlayerId};
use crate::zone::Zone;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;

/// What an emblem without a name is made as (`GameObject::is_nameless_emblem`).
pub(crate) const EMBLEM: &str = "Emblem";

/// Which ability of an object it is, whatever other abilities the object
/// gains or loses: what a limit on it ("only once each turn", "only once",
/// "do this only once each turn") is remembered by. Rule 602.5c: an ability
/// acquired from another object is another ability than an identically
/// worded one from elsewhere.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AbilityIdentity {
    /// Its own: the ability number `index` of `card`, the card, face or
    /// half (of a Room) it is, or is a copy of, by its name.
    Own { card: String, index: usize },
    /// Given to it by `object`: the `nth` of those that object's ability
    /// `ability` gives; or, for "has all activated abilities of [objects]",
    /// that ability itself.
    From {
        object: ObjectId,
        ability: Box<AbilityIdentity>,
        nth: usize,
    },
    /// Given to it by the continuous effect with this timestamp (of a
    /// resolved spell or ability, a counter, ...): the `nth`.
    Effect { timestamp: u64, nth: usize },
    /// The `nth` of those the rules give it (305.6, 702.147a).
    Rules { nth: usize },
    /// The ability with this index among those the object has or, once it
    /// has left the battlefield, had as it last existed there; and in a
    /// game saved before abilities had identities.
    #[serde(untagged)]
    Index(usize),
}

/// Whether the ability `identity`, with that `index` now, is on the list
/// (by its index, in a game saved before abilities had identities).
pub(crate) fn times_listed(
    list: &[AbilityIdentity],
    identity: &AbilityIdentity,
    index: usize,
) -> usize {
    list.iter()
        .filter(|a| *a == identity || **a == AbilityIdentity::Index(index))
        .count()
}

fn resolutions_or_map_by_index<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Vec<(AbilityIdentity, u32)>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Saved {
        List(Vec<(AbilityIdentity, u32)>),
        ByIndex(BTreeMap<String, u32>),
    }
    Ok(match Saved::deserialize(d)? {
        Saved::List(list) => list,
        Saved::ByIndex(map) => map
            .into_iter()
            .filter_map(|(i, n)| Some((AbilityIdentity::Index(i.parse().ok()?), n)))
            .collect(),
    })
}

#[derive(
    Clone,
    Debug,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum CounterKind {
    PlusOnePlusOne,
    MinusOneMinusOne,
    Loyalty,
    Named(String),
}

impl CounterKind {
    /// The kind as a JSON map key: the variant's name, or a named counter's
    /// name (JSON object keys must be strings).
    pub fn key(&self) -> &str {
        match self {
            CounterKind::PlusOnePlusOne => "PlusOnePlusOne",
            CounterKind::MinusOneMinusOne => "MinusOneMinusOne",
            CounterKind::Loyalty => "Loyalty",
            CounterKind::Named(name) => name,
        }
    }

    /// The inverse of `key`.
    pub fn from_key(key: &str) -> CounterKind {
        match key {
            "PlusOnePlusOne" => CounterKind::PlusOnePlusOne,
            "MinusOneMinusOne" => CounterKind::MinusOneMinusOne,
            "Loyalty" => CounterKind::Loyalty,
            name => CounterKind::Named(name.to_string()),
        }
    }

    /// A finality counter (rule 122.1h).
    pub fn finality() -> CounterKind {
        CounterKind::Named("finality".to_string())
    }

    /// A poison counter (rule 122.1f), as a player's counter is named when
    /// counters put on a player are replaced (122.6).
    pub fn poison() -> CounterKind {
        CounterKind::Named("poison".to_string())
    }

    /// An energy counter (rules 107.14, 122.1: a counter a player has;
    /// "{E}").
    pub fn energy() -> CounterKind {
        CounterKind::Named("energy".to_string())
    }

    /// A rad counter (rules 122.1i, 729: a counter a player has).
    pub fn rad() -> CounterKind {
        CounterKind::Named("rad".to_string())
    }

    /// An experience counter (rule 122.1: a counter a player has), which
    /// only the cards that give and count them mention.
    pub fn experience() -> CounterKind {
        CounterKind::Named("experience".to_string())
    }

    /// A shield counter (rule 122.1c).
    pub fn shield() -> CounterKind {
        CounterKind::Named("shield".to_string())
    }

    /// A stun counter (rule 122.1d).
    pub fn stun() -> CounterKind {
        CounterKind::Named("stun".to_string())
    }

    /// A hone counter (rule 122.1j).
    pub fn hone() -> CounterKind {
        CounterKind::Named("hone".to_string())
    }

    /// A lore counter (rule 715.3: Sagas use them to track their progress).
    pub fn lore() -> CounterKind {
        CounterKind::Named("lore".to_string())
    }

    /// A defense counter (rule 122.1g: the number on a battle is its
    /// defense, 310.4c).
    pub fn defense() -> CounterKind {
        CounterKind::Named("defense".to_string())
    }

    /// A "+X/+Y" or "-X/-Y" counter (rule 122.1a): `PlusOnePlusOne` and
    /// `MinusOneMinusOne` for +1/+1 and -1/-1 (rule 122.3 annihilates only
    /// those), a named counter such as "+1/+0" or "-0/-2" otherwise. Each
    /// sign covers both numbers, as the counters are printed.
    pub fn power_toughness(power: i32, toughness: i32) -> CounterKind {
        match (power, toughness) {
            (1, 1) => CounterKind::PlusOnePlusOne,
            (-1, -1) => CounterKind::MinusOneMinusOne,
            (p, t) if p < 0 || t < 0 => CounterKind::Named(format!("-{}/-{}", p.abs(), t.abs())),
            (p, t) => CounterKind::Named(format!("+{p}/+{t}")),
        }
    }

    /// Rule 122.1a: what a counter of this kind adds to power and
    /// toughness (applied in layer 7c, 613.4c), if it's a "+X/+Y" or
    /// "-X/-Y" counter.
    pub fn power_toughness_change(&self) -> Option<(i32, i32)> {
        match self {
            CounterKind::PlusOnePlusOne => Some((1, 1)),
            CounterKind::MinusOneMinusOne => Some((-1, -1)),
            CounterKind::Loyalty => None,
            CounterKind::Named(name) => {
                let sign = match name.chars().next()? {
                    '+' => 1,
                    '-' => -1,
                    _ => return None,
                };
                let (p, t) = name[1..].split_once('/')?;
                let t = t.strip_prefix(if sign > 0 { '+' } else { '-' })?;
                let p: i32 = p.parse().ok()?;
                let t: i32 = t.parse().ok()?;
                Some((sign * p, sign * t))
            }
        }
    }
}

/// How a phased-out permanent phased out (rule 702.26).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct PhasedOut {
    /// Rule 702.26a: the player under whose control it phased out; it
    /// phases in during that player's untap step.
    pub controller: PlayerId,
    /// Rule 702.26g: it phased out indirectly, with the permanent it's
    /// attached to (this one), and phases in only with it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub with: Option<ObjectId>,
    /// "[It] can't phase in" for this long (rules 611.2a-b): it skips
    /// phasing in during the untap step (702.26a) while the duration lasts:
    /// `UntilEndOfYourNextTurn` ends in that turn's cleanup step (514.2), a
    /// "for as long as" duration once it no longer holds. (The
    /// `cant_phase_in_until_end_of_turn_of` pair `[player, turn]` of states
    /// saved before it was a duration still reads, as
    /// `UntilEndOfYourNextTurn`.)
    #[serde(
        default,
        alias = "cant_phase_in_until_end_of_turn_of",
        deserialize_with = "duration_or_player_turn",
        skip_serializing_if = "Option::is_none"
    )]
    pub cant_phase_in: Option<crate::state::Duration>,
    /// "Phases out until [this permanent] leaves the battlefield": it
    /// phases in as that one leaves, not during the untap step.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until_leaves: Option<PhasedOutUntilLeaves>,
}

/// `PhasedOut::until_leaves`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct PhasedOutUntilLeaves {
    /// The permanent whose leaving the battlefield phases it in.
    pub source: ObjectId,
    /// "Tap [it] as it phases in this way."
    #[serde(default)]
    pub tapped: bool,
}

/// `PhasedOut::cant_phase_in`, or the `[player, turn]` pair it replaced.
fn duration_or_player_turn<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<crate::state::Duration>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum DurationOrPair {
        Pair(PlayerId, u32),
        Duration(Option<crate::state::Duration>),
    }
    Ok(match DurationOrPair::deserialize(d)? {
        DurationOrPair::Pair(player, turn) => {
            Some(crate::state::Duration::UntilEndOfYourNextTurn { player, turn })
        }
        DurationOrPair::Duration(d) => d,
    })
}

/// Rule 702.16p: what was already attached to a permanent when the
/// protection an Aura gives it started to apply
/// (`Ability::ProtectionKeepingAttached`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct AlreadyAttached {
    /// The permanent the protection applies to.
    pub to: ObjectId,
    /// What was attached to it then and has been since.
    pub objects: Vec<ObjectId>,
}

/// What an attacking creature is attacking (rules 506.3, 508.1b): a
/// player, a planeswalker, or a battle (310.5).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, schemars::JsonSchema)]
pub enum AttackTarget {
    Player(PlayerId),
    Planeswalker(ObjectId),
    /// Rules 310.5 / 310.9b: a battle, attacked by a player for whom its
    /// protector is a defending player (a Siege by its own controller).
    Battle(ObjectId),
    /// Rule 506.4c: no player, planeswalker or battle: what it attacked was
    /// removed from combat while still on the battlefield. `defending` is
    /// the defending player it had (508.5).
    Nothing {
        defending: PlayerId,
        /// Rule 702.19e: what it attacked was a planeswalker.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        was_planeswalker: bool,
    },
}

/// A direction around the table ("choose left or right"): left is the way
/// the turn passes (rule 103.1).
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
pub enum Direction {
    Left,
    Right,
}

impl Direction {
    /// How the message catalog selects its word.
    pub(crate) fn key(self) -> &'static str {
        match self {
            Direction::Left => "left",
            Direction::Right => "right",
        }
    }
}

/// Rule 702.95b: a soulbond pairing, as one of the two paired creatures
/// holds it (`GameObject::paired`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Pairing {
    /// The creature it's paired with.
    pub with: ObjectId,
    /// The player who controlled the soulbond ability that paired them
    /// (702.95a: "for as long as both remain ... under your control").
    pub controller: PlayerId,
}

/// Rules 601.2h / 106.3: the mana from one source spent to pay a spell's
/// total cost.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ManaSpentFrom {
    /// The source of the mana (rule 106.3: the permanent whose ability, or
    /// the spell that, produced it), by the id it had then.
    pub source: ObjectId,
    /// The source as it was when the mana was spent: its last known
    /// information if it had left the battlefield (a Treasure sacrificed
    /// for the mana, rules 113.7a / 608.2h).
    pub as_spent: crate::event::LastKnown,
    /// How much of the mana came from it.
    pub amount: u32,
}

/// Rule 607.2d: the choices of a permanent ("as this enters, choose a
/// creature type") that its abilities linked to them refer to. Set aside while
/// it's a copy of something else (607.5a).
#[derive(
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
#[serde(default)]
pub struct LinkedChoices {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creature_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub second_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<crate::mana::Color>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub second_color: Option<crate::mana::Color>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub second_name: Option<String>,
    /// Who made them secretly (`GameObject::chosen_secretly_by`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secretly_by: Option<PlayerId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchor: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_type: Option<crate::card::CardType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub player: Option<PlayerId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parity: Option<u32>,
}

impl LinkedChoices {
    pub fn is_none(&self) -> bool {
        *self == LinkedChoices::default()
    }
}

impl GameObject {
    /// Makes `choices` this object's choices, and returns those it had.
    pub(crate) fn replace_choices(&mut self, choices: LinkedChoices) -> LinkedChoices {
        use std::mem::replace;
        LinkedChoices {
            creature_type: replace(&mut self.chosen_creature_type, choices.creature_type),
            second_type: replace(&mut self.second_chosen_type, choices.second_type),
            color: replace(&mut self.chosen_color, choices.color),
            second_color: replace(&mut self.second_chosen_color, choices.second_color),
            name: replace(&mut self.chosen_name, choices.name),
            second_name: replace(&mut self.second_chosen_name, choices.second_name),
            secretly_by: replace(&mut self.chosen_secretly_by, choices.secretly_by),
            anchor: replace(&mut self.chosen_anchor, choices.anchor),
            card_type: replace(&mut self.chosen_card_type, choices.card_type),
            player: replace(&mut self.chosen_player, choices.player),
            number: replace(&mut self.chosen_number, choices.number),
            parity: replace(&mut self.chosen_parity, choices.parity),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct GameObject {
    pub id: ObjectId,
    /// The printed characteristics (rule 109.3 / 613.1a base values).
    // Shared between states (cloning a state doesn't copy it); change it
    // with `Arc::make_mut` or by assigning a new one. Saved by reference
    // when it's the printed card (`crate::saved_cards`).
    #[serde(with = "crate::saved_cards::card")]
    #[schemars(with = "crate::saved_cards::SavedCard")]
    pub card: Arc<CardDefinition>,
    pub owner: PlayerId,
    /// Rules 109.4 / 108.4a: who controls it now, with the control-changing
    /// effects applied (613.1b; `engine::control`).
    pub controller: PlayerId,
    /// Rules 110.2 / 110.2b: who controls it apart from the control-changing
    /// effects, while any applies to it; without one, that's `controller`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_controller: Option<PlayerId>,
    pub zone: Zone,
    pub tapped: bool,
    /// Damage marked on a creature or battle this turn (rule 120.6).
    pub damage: i32,
    /// How much of `damage` each source dealt, by the source's id ("lethal
    /// damage dealt by a single source",
    /// `Restriction::LethalDamageOnlyFromOneSource`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub damage_by_source: BTreeMap<ObjectId, i32>,
    /// Rule 704.5h: has been dealt damage by a source with deathtouch since
    /// state-based actions were last checked.
    pub deathtouch_damage: bool,
    /// Counters on it, keyed in JSON by `CounterKind::key` ("PlusOnePlusOne",
    /// "Loyalty", or a named counter's name such as "page").
    #[serde(with = "counter_map")]
    #[schemars(with = "BTreeMap<String, u32>")]
    pub counters: BTreeMap<CounterKind, u32>,
    /// Rule 613.7c: the timestamp the counters of each kind share (that of
    /// the latest one put on it). Counters it entered with have the
    /// object's own timestamp.
    #[serde(default, with = "counter_map")]
    #[schemars(with = "BTreeMap<String, u64>")]
    pub counter_timestamps: BTreeMap<CounterKind, u64>,
    /// Rule 302.6: false once continuously controlled since the start of the
    /// controller's most recent turn.
    pub summoning_sick: bool,
    pub attacking: Option<AttackTarget>,
    /// Attackers this creature is blocking.
    pub blocking: Vec<ObjectId>,
    /// Rule 509.1h: stays blocked even if all blockers leave combat.
    pub blocked: bool,
    /// Rule 702.22c: the other creatures of the band it attacks in, as the
    /// band was announced. One that has left combat may still be named: two
    /// creatures are in the same band while both attack and each names the
    /// other (`PermanentView::banded_with` lists those).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub banded_with: Vec<ObjectId>,
    /// Rule 613.7: order in which objects entered their zone.
    pub timestamp: u64,
    /// Rule 702.33d: entered from a kicked spell. Rule 400.7d: a permanent
    /// may refer to the spell it was (kicked, cast, X), so those carry over.
    pub kicked: bool,
    /// Rule 702.33f: which of its kicker costs were paid, bit `i` for the
    /// `i`-th kicker listed ("Kicker [A] and/or [B]"); 0 when unknown.
    #[serde(default)]
    pub kicked_with: u32,
    /// Rule 702.5d: the player this Aura enchants (an Aura attached to a
    /// player has no `attached_to`).
    #[serde(default)]
    pub attached_to_player: Option<PlayerId>,
    /// Rules 303.4b / 301.5a: what this Aura or Equipment is attached to.
    pub attached_to: Option<ObjectId>,
    /// Rule 602.5b: the "once each turn" abilities activated this turn.
    pub abilities_activated_this_turn: Vec<AbilityIdentity>,
    /// A card was played this turn thanks to this permanent's static
    /// permission ("once during each of your turns, you may play ...").
    #[serde(default)]
    pub permission_used_this_turn: bool,
    /// Rule 601.3: the permanent types already played this turn by this
    /// permanent's "a land and a permanent spell of each permanent type"
    /// permission (Muldrotha); a new object has a fresh permission (400.7).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub permanent_types_played_this_turn: Vec<crate::card::CardType>,
    /// Cards an effect exiled "with" this object, for its linked abilities
    /// ("the exiled card", rules 406.6, 607.2); kept across its zone
    /// changes. Rule 707.7: a copy's copied linked abilities are linked on
    /// the copy, through its own list.
    pub exiled_with: Vec<ObjectId>,
    /// Cards exiled "until this permanent leaves the battlefield" (rule
    /// 610.3), which return when it leaves; not part of `exiled_with`
    /// (406.5: exiled cards that may return are tracked by how they will).
    pub exiled_until_leaves: Vec<ObjectId>,
    /// The player whose ability exiled this card, on a card in exile
    /// ("if it was exiled by an ability you controlled", rules 109.5,
    /// 113.8); `None` if a spell, a cost or a rule did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exiled_by_ability_of: Option<PlayerId>,
    /// Rule 607.2c: permanents an ability of this object put onto the
    /// battlefield, for its linked abilities ("the creature put onto the
    /// battlefield with this enchantment"); as they were on entering.
    #[serde(default)]
    pub linked_objects: Vec<ObjectId>,
    /// Rule 607.2g: the life paid "as this entered" ("pay any amount of
    /// life"), for the linked ability that refers to it.
    #[serde(default)]
    pub life_paid_on_entry: Option<u32>,
    /// Rule 607.2f: "odd" (1) or "even" (0), chosen as it entered.
    #[serde(default)]
    pub chosen_parity: Option<u32>,
    /// Rules 607.2d / 614.12a: "left" or "right", chosen last: as it entered,
    /// or as its ability resolved (`Effect::ChooseDirection`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chosen_direction: Option<Direction>,
    /// Rules 614.12a / 707.2c: the copiable values of the object chosen as
    /// this entered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chosen_copy_values: Option<Box<CardDefinition>>,
    /// Rule 607.2e: the type of mana an ability of this object noted ("the
    /// last noted type"), for its linked ability.
    #[serde(default)]
    pub noted_mana: Option<crate::mana::ManaType>,
    /// Rule 607.2e: all the mana that ability noted ("the last noted type and
    /// amount of mana").
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub noted_amount: Vec<crate::mana::ManaType>,
    /// Rule 607.2e: the creature types its abilities noted
    /// (`Effect::NoteCreatureType`, `Effect::NoteCreatureTypeOf`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub noted_types: Vec<String>,
    /// Rule 706.8a: the results of dice stored on this permanent.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stored_results: Vec<crate::mechanics::dice::StoredResult>,
    /// Rule 601.2i: this object was cast (as opposed to put onto the
    /// battlefield), and where from; carried from the stack to the battlefield.
    pub cast: bool,
    pub cast_from_hand: bool,
    #[serde(default)]
    pub cast_from_graveyard: bool,
    /// Rules 614.1c / 400.7i: played by an effect that says a land played
    /// this way enters tapped (set as it's played, carried as it enters).
    #[serde(default)]
    pub played_enters_tapped: bool,
    /// Rule 110.5b: the instruction putting it onto the battlefield says it
    /// enters tapped ("put it onto the battlefield tapped", "create a
    /// tapped token"; set before it moves, carried as it enters), which
    /// replacement effects on how it enters then modify (614.1c).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub put_onto_battlefield_tapped: bool,
    /// Rule 303.4f: the instruction putting this Aura onto the battlefield
    /// says it's attached to a [filter] of its controller's choice ("attached
    /// to a creature you control"; set before it moves, carried as it
    /// enters): what it enchants is chosen among those as it enters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub put_onto_battlefield_enchanting: Option<crate::target::ObjectFilter>,
    /// Rule 122.6a: the counters the instruction putting it onto the
    /// battlefield says it enters with ("put it onto the battlefield with a
    /// stun counter on it"; set before it moves, carried as it enters),
    /// which replacement effects on counters then modify (614.1c, 614.16).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub put_onto_battlefield_with: Vec<(CounterKind, u32)>,
    /// Rules 614.1c / 614.12: counters a resolving effect says it enters
    /// with only if it enters as a permanent matching the filter ("if a
    /// creature enters this way, it enters with an additional +1/+1
    /// counter"; `Effect::EntersWithCounters`), judged as it exists on the
    /// battlefield. Set before it moves, carried as it enters.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub put_onto_battlefield_with_if: Vec<(crate::target::ObjectFilter, CounterKind, u32)>,
    /// Rule 702.167c: the exiled cards used to craft this permanent (exiled
    /// to pay the cost of the craft ability that put it onto the
    /// battlefield), for its abilities that refer to them
    /// (`SourceRelation::UsedToCraftIt`); as they were in exile, so a card
    /// that has left exile since (a new object, 400.7) is no longer one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub crafted_with: Vec<ObjectId>,
    /// Rules 702.66a / 400.7d: the cards exiled to pay the delve cost of
    /// the spell this is (or was), as they are in exile, for its abilities
    /// that refer to them ("a card exiled with this creature's delve
    /// ability", `SourceRelation::ExiledWithDelve`); a card that has left
    /// exile since (a new object, 400.7) is no longer one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub delved: Vec<ObjectId>,
    /// Rules 702.138a / 400.7d: the cards exiled to pay the escape cost of
    /// the spell this is (or was), as they are in exile, for its abilities
    /// that refer to them ("cards exiled with this creature",
    /// `SourceRelation::ExiledWithEscape`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exiled_to_escape: Vec<ObjectId>,
    /// Rule 307.5a: cast any time a sorcery couldn't have been (not in its
    /// caster's main phase with an empty stack).
    #[serde(default)]
    pub cast_when_sorcery_couldnt: bool,
    /// Rule 601.2i: the conditions of the spell's `Condition::WhenCast`
    /// that held as it became cast ("if you controlled a Mount as you cast
    /// this spell").
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub held_as_cast: Vec<crate::effect::Condition>,
    /// The X chosen when this was cast (rule 107.3), for "enters with X".
    pub x: u32,
    /// Rule 601.2h: the mana spent to pay this spell's total cost, one
    /// entry per mana, for "the amount of mana spent to cast it" and "the
    /// number of colors of mana spent to cast it"; carried from the stack to
    /// the permanent the spell becomes (rule 400.7d: a permanent may refer to
    /// the spell it was). Empty for anything that wasn't cast, and for a copy
    /// of a spell (rule 707.10: a copy isn't cast, so no mana was spent on
    /// it).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mana_spent_to_cast: Vec<crate::mana::ManaType>,
    /// Rules 107.4h / 601.2h: the mana from snow sources among it ("the
    /// amount of {S} spent to cast it"), each unit's type; carried to the
    /// permanent like `mana_spent_to_cast` (400.7d).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mana_spent_snow: Vec<crate::mana::ManaType>,
    /// Rules 107.3 / 601.2h: the mana among it spent on an X whose payment is
    /// restricted ("the amount of {B} spent on X"), each unit's type;
    /// carried to the permanent like `mana_spent_to_cast` (400.7d).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mana_spent_on_x: Vec<crate::mana::ManaType>,
    /// Rules 601.2h / 106.3: where that mana came from ("if mana from a
    /// Treasure was spent to cast it"), one entry per source; carried to
    /// the permanent like `mana_spent_to_cast` (400.7d). Mana with no
    /// source in the game isn't listed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mana_spent_sources: Vec<ManaSpentFrom>,
    /// Rules 601.2h / 702.132a: the player other than the caster who spent
    /// mana to cast it (assist), if one did; carried to the permanent like
    /// `mana_spent_to_cast` (400.7d).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub helped_by: Option<PlayerId>,
    /// The "triggers only once each turn" abilities already triggered.
    pub triggers_fired_this_turn: Vec<AbilityIdentity>,
    /// The "triggers only once" abilities already triggered (rule 603.2; a
    /// new object starts afresh, 400.7).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub triggers_fired_ever: Vec<AbilityIdentity>,
    /// Rule 603.2h: the "do this only once each turn" abilities whose
    /// instruction has been followed this turn (`Effect::DoneOnceThisTurn`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub done_once_this_turn: Vec<AbilityIdentity>,
    /// How many times each ability resolved this turn. (A save from before
    /// abilities had identities has a map by index.)
    #[serde(deserialize_with = "resolutions_or_map_by_index")]
    pub ability_resolutions_this_turn: Vec<(AbilityIdentity, u32)>,
    /// The turn on which this object entered its current zone.
    pub zone_entered_turn: u32,
    /// Modes already chosen for "choose one that hasn't been chosen".
    pub chosen_modes: Vec<usize>,
    /// Modes chosen this turn, for "choose one that hasn't been chosen this
    /// turn" (rule 700.2); cleared as each turn begins.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub chosen_modes_this_turn: Vec<usize>,
    /// Rules 707.13 / 607.2d: the cards whose names were chosen for "a card
    /// name that hasn't been chosen" (`Effect::CastCopyOfCardNotYetChosen`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub chosen_cards: Vec<crate::card::OracleId>,
    /// Rules 701.46a / 611.2a: "the next time it adapts this turn, it
    /// adapts as though it had no +1/+1 counters on it"; used up by that
    /// adapt, cleared as each turn begins (a new object starts without it,
    /// 400.7).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub adapts_as_though_no_counters: bool,
    /// The id this object had in its previous zone (rule 400.7), for
    /// "enchanted creature" look-backs. Read with [`Self::former_id`] or
    /// [`Self::came_from`].
    pub previous_id: Option<ObjectId>,
    /// "Activate only once": the abilities used for good.
    pub abilities_activated_ever: Vec<AbilityIdentity>,
    /// Rule 707.10: a copy of a spell on the stack; it ceases to exist when
    /// it leaves the stack (707.10a).
    pub is_copy: bool,
    /// Rule 702.29a: this card is being discarded as the cost of its
    /// cycling ability (it "was cycled"), for replacements of the move
    /// (`Predicate::BeingCycled`); the card it becomes is a new object.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub being_cycled: bool,
    /// Rule 702.128b: a token created by a resolving embalm ability is
    /// "embalmed" (`CopyCountersIf::Embalmed`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub embalmed: bool,
    /// Rules 115.1 / 611.2a: for what holds the abilities an effect gave a
    /// player, the targets of the spell or ability that gave them ("the
    /// next time you would draw a card this turn, this deals 2 damage to
    /// any target instead").
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub kept_targets: Vec<Option<crate::target::Target>>,
    /// Rule 614.12a: choices made as this permanent entered ("as this
    /// enters, choose a creature type / color / card name"). A chosen basic
    /// land type is "the chosen type" too.
    pub chosen_creature_type: Option<String>,
    /// The second of two chosen types ("choose two basic land types",
    /// "choose a land type and a basic land type").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub second_chosen_type: Option<String>,
    pub chosen_color: Option<crate::mana::Color>,
    /// Rules 614.12a / 105.1: "choose two colors": the second, a different
    /// color from `chosen_color` (`EnterChoiceKind::SecondColor`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub second_chosen_color: Option<crate::mana::Color>,
    pub chosen_name: Option<String>,
    /// Rules 614.12a / 201.4: the second name chosen for it, by an opponent
    /// (`EnterChoiceKind::SecondCardName`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub second_chosen_name: Option<String>,
    /// Rule 607.2d: the names chosen for it before the last one
    /// (`chosen_name`), for "a name chosen for this"
    /// (`SourceRelation::AnyNameChosen`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub earlier_chosen_names: Vec<String>,
    /// Rules 607.2d / 608.2d: the player who secretly made this object's
    /// choices ("secretly choose Human, Merfolk, or Goblin"): only they see
    /// them (`GameState::view_for`) until they're revealed (701.20a,
    /// `Cost::RevealChosenCreatureType`), which clears this.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chosen_secretly_by: Option<PlayerId>,
    /// Rule 614.12c: the anchor word chosen as it entered (0 or 1).
    #[serde(default)]
    pub chosen_anchor: Option<usize>,
    /// Rules 614.12a / 607.2d: "as this enters, each player chooses [word A]
    /// or [word B]": who chose which (0 or 1), in the order they chose.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub words_chosen: Vec<(PlayerId, usize)>,
    /// Rule 614.12a: "as this enters, choose a card type" (205.2a).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chosen_card_type: Option<crate::card::CardType>,
    /// Rules 614.12a / 607.2d: "as this enters, choose [a player / an
    /// opponent]": "the chosen player".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chosen_player: Option<PlayerId>,
    /// Rules 607.2d / 608.2d: the player who secretly made that choice
    /// ("secretly choose an opponent"), as `chosen_secretly_by` is of the
    /// creature type; `Cost::RevealChosenPlayer` clears it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub player_chosen_secretly_by: Option<PlayerId>,
    /// Rule 607.2: the player who last became the target of an ability of
    /// this object, for another of its abilities that says "that player"
    /// (`PlayerRef::LastTargeted`); kept only on an object with one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_targeted: Option<PlayerId>,
    /// Rules 310.9 / 310.9a: a battle's protector, chosen as it entered
    /// (310.12a: a Siege's is an opponent of its controller); 310.9g: it
    /// doesn't change if the permanent stops being a battle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protector: Option<PlayerId>,
    /// Rule 607.2d: the number chosen last ("choose a number between 0 and
    /// 7" as it entered or as its ability resolved).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chosen_number: Option<u32>,
    /// Rule 607.2d: the numbers chosen for it by an ability that chooses one
    /// "that hasn't been chosen" (`Effect::SecretlyChooseNumbers`), once
    /// revealed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub numbers_chosen: Vec<u32>,
    /// The turn it last noted a mana value, and the greatest it noted that
    /// turn (`mechanics::noted_mana_value`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub greatest_noted: Option<(u32, u32)>,
    /// Rules 309.4 / 309.4a: on a dungeon, the room its owner's venture
    /// marker is in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub venture_room: Option<u32>,
    /// Rule 607.2: the objects its ability chose most recently ("choose a
    /// creature card exiled with this"), for its linked ability referring
    /// to "the last chosen card" (`Effect::RememberChosen`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub remembered: Vec<ObjectId>,
    /// Rule 702.122c: the creatures tapped to pay its crew costs this
    /// turn ("crewed by").
    #[serde(default)]
    pub crewed_by: Vec<ObjectId>,
    /// Face down: a card exiled face down (rule 406.3: it has no
    /// characteristics, 406.3a), or, with `face_down_as`, a face-down spell
    /// or permanent (708).
    #[serde(default)]
    pub face_down: bool,
    /// Rule 406.3a: a card exiled face down that was turned face up just
    /// before a player announced they were playing it
    /// (`mechanics::face_down::turn_up_to_play`): it's still one that only
    /// what lets them look at it and play it lets them play (406.3b).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub turned_up_to_play: bool,
    /// Rules 708.2 / 708.6: for a face-down spell or permanent (or a card
    /// being turned face down to become one), which ability or rule made it
    /// face down: that decides its face-down characteristics and how it may
    /// be turned face up (`crate::mechanics::face_down`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub face_down_as: Option<crate::mechanics::face_down::FaceDown>,
    /// Rules 110.5 / 710.4: this permanent's flipped status, which it keeps
    /// for as long as it's on the battlefield, whatever it's a copy of
    /// (110.5c). While it's flipped, its `card` is the bottom half of a flip
    /// card (`crate::mechanics::flip`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub flipped: bool,
    /// Rule 702.170a: the turn this card became plotted (it's in exile).
    #[serde(default)]
    pub plotted_turn: Option<u32>,
    /// Rules 707.5 / 613.2a: this permanent entered as a copy, and `card`
    /// holds the copied values; this is the card it really is, which it is
    /// again once it leaves the battlefield (400.7).
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::saved_cards::optional_card"
    )]
    #[schemars(with = "Option<crate::saved_cards::SavedCard>")]
    pub original_card: Option<Arc<CardDefinition>>,
    /// Rules 701.42a / 713.1a: a melded permanent is one object represented
    /// by two cards: these, front face up (its `card` is the combined back
    /// face, `crate::card::Meld::BackFace`). Rule 713.8: when it leaves
    /// the battlefield, each becomes an object of its own. Empty for
    /// anything else. Saved by reference, like `card`.
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        with = "crate::saved_cards::arc_cards"
    )]
    #[schemars(with = "Vec<crate::saved_cards::SavedCard>")]
    pub melded: Vec<Arc<CardDefinition>>,
    /// Rules 608.2h / 707.2: in the last known information of a permanent
    /// that left the battlefield (`GameState::last_known`), whose `card`
    /// holds every characteristic as it last existed, its copiable values
    /// then (what a copy of it "as it last existed" copies).
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::saved_cards::optional_card"
    )]
    #[schemars(with = "Option<crate::saved_cards::SavedCard>")]
    pub copiable_as_it_left: Option<Arc<CardDefinition>>,
    /// Rules 208.4b / 608.2h: in the last known information of a permanent
    /// that left the battlefield, its base power as it last existed, when
    /// that wasn't its power (`GameState::last_known_base_power`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_power_as_it_left: Option<i32>,
    /// Rules 208.4b / 608.2h: likewise its base toughness, when that wasn't
    /// its toughness (`GameState::last_known_base_toughness`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_toughness_as_it_left: Option<i32>,
    /// Rules 113.1b / 611.2: an object in the command zone standing for the
    /// abilities an effect gave a player (`Effect::GrantPlayerAbilities`),
    /// which are its abilities; it's there as long as the effect lasts
    /// (`ContinuousEffectKind::PlayerAbilities`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub gives_player_abilities: bool,
    /// Rule 114.2: for an emblem or another object in the command zone, the
    /// spell or ability that created it, for display.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<crate::state::EffectOrigin>,
    /// Rule 114.2: for an emblem, the object whose ability created it, as it
    /// was then: what that object exiles is exiled with the emblem too, so
    /// "cards exiled with [it]" still means them once it has left.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emblem_from: Option<ObjectId>,
    /// Rules 723.3a / 723.3c: this permanent is prepared; the value is the
    /// copy of its prepare spell in exile that its controller may cast.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prepared: Option<ObjectId>,
    /// Rule 716.3d: this card was exiled as the Adventure spell it was
    /// resolved; this player (that spell's controller) may play it for as
    /// long as it remains exiled (a new object elsewhere, 400.7).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_adventure: Option<PlayerId>,
    /// Rule 702.75a: this card was exiled face down by a hideaway ability
    /// and has "The player who controls the permanent that exiled this
    /// card may look at this card in the exile zone" (that permanent has it
    /// in `exiled_with`; `GameState::visible_to`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hidden_away: bool,
    /// Rule 601.2a: the zone the spell was cast from (the card moved from
    /// there to the stack); carried to the permanent it becomes (400.7d).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cast_from_zone: Option<Zone>,
    /// Rule 601.3: what let it be cast from there was its own ability ("you
    /// may cast this card from your graveyard"), not another permission;
    /// carried to the permanent it becomes (400.7d).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cast_by_its_permission: bool,
    /// Rule 601.2a: the player who cast the spell (who put it on the stack
    /// as it began to be cast); carried to the permanent it becomes
    /// (400.7d), whoever controls it now ("you cast it").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cast_by: Option<PlayerId>,
    /// Rule 305.1: the player who played this land, set as it's played.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub land_played_by: Option<PlayerId>,
    /// Rules 400.7d / 601.2i: the spell this permanent was (its object on
    /// the stack), for "if it was the second spell you cast this turn";
    /// `None` for a permanent that wasn't a cast spell.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spell_it_was: Option<ObjectId>,
    /// Rule 603.6a: the zone this permanent entered the battlefield from
    /// (`None` for a token created on it; the stack for one that a copy of a
    /// permanent spell became, 608.3f); for a card in exile, the zone it
    /// was exiled from (rule 610.3: an "until" effect returns it there).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entered_from: Option<Zone>,
    /// Rule 702.16p: for an Aura granting "protection from [quality]. This
    /// effect doesn't remove [permanents] that are already attached to it",
    /// what was; brought up to date as state-based actions are checked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub already_attached: Option<AlreadyAttached>,
    /// Rules 302.2 / 116.2a / 608.2c: the player who put this permanent onto
    /// the battlefield, if it isn't the one whose control it was put there
    /// under ("return target creature card to the battlefield under its
    /// owner's control": whoever follows the instruction). Set on the
    /// card before it moves, carried as it enters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub put_by: Option<PlayerId>,
    /// Rules 118.9 / 601.2b: the alternative cost paid to cast the spell
    /// ("cast for its warp cost", "if this spell's mayhem cost was paid");
    /// carried to the permanent it becomes (400.7d).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alternative_cost_paid: Option<crate::action::AlternativeCost>,
    /// Rules 702.185a-b: a warped card in exile, exiled by warp's delayed
    /// triggered ability on this turn; its owner may cast it after that
    /// turn has ended, for as long as it remains exiled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub warped_turn: Option<u32>,
    /// Rule 701.65a: a card exiled by airbending; its owner may cast it by
    /// paying {2} for as long as it remains exiled.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub airbent: bool,
    /// Rule 707.10: for a card in exile, the spell it was, which an effect
    /// may put it back onto the stack as a copy of
    /// (`mechanics::remembered_spell`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remembered_spell: Option<Box<crate::mechanics::remembered_spell::RememberedSpell>>,
    /// Rules 707.10 / 608.3: this spell is a card put onto the stack as a
    /// copy of a spell; the permanent it becomes keeps the copied values.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_remembered_spell: bool,
    /// Rules 702.143a / 702.143c: a foretold card, exiled face down by
    /// foretelling on this turn; its owner may look at it and cast it for
    /// its foretell cost after that turn has ended.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foretold_turn: Option<u32>,
    /// Rule 702.143c: this spell was a foretold card before it was cast
    /// ("if this spell was foretold"), however it was cast; carried to the
    /// permanent it becomes (400.7d).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub was_foretold: bool,
    /// Rule 702.35a: this card in exile was discarded and exiled by madness.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub exiled_by_madness: bool,
    /// Rules 702.143d-e: the foretell cost this card had as it was foretold
    /// (granted ones included); a foretold card keeps it in exile after
    /// the effect granting it ends.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foretell_cost: Option<crate::ability::KeywordCost>,
    /// Rule 120.1: this permanent has dealt combat damage since it entered
    /// the battlefield (a new object after a zone change, 400.7).
    #[serde(default)]
    pub dealt_combat_damage: bool,
    /// Rule 120.1: this permanent has dealt damage, of any kind, since it
    /// entered the battlefield (a new object after a zone change, 400.7).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub dealt_damage: bool,
    /// Rule 702.158b: the sector designation (`crate::mechanics::sector`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sector: Option<crate::mechanics::sector::Sector>,
    /// "Note the name of [a card] and put it onto the battlefield face
    /// down": that card (`FaceDown::NotedSpell`); not copiable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub noted_card: Option<crate::card::OracleId>,
    /// Rules 701.60a-b: the suspected designation (until it leaves the
    /// battlefield, a new object then, 400.7, or an effect ends it).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub suspected: bool,
    /// Rules 701.15b / 608.2h: the players who had goaded this permanent as it
    /// left the battlefield; empty while it's there (`GameState::goaders`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub goaded_as_it_left: Vec<PlayerId>,
    /// Rules 506.5 / 603.10a: this permanent was the only one attacking, or
    /// the only one blocking, as it left the battlefield; false while it's
    /// there.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub alone_in_combat_as_it_left: bool,
    /// Rule 701.64b: the harnessed designation, kept until it leaves the
    /// battlefield (a new object then, 400.7).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub harnessed: bool,
    /// Rule 702.112b: the renowned designation, kept until it leaves the
    /// battlefield (a new object then, 400.7).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub renowned: bool,
    /// Rule 701.37b: the monstrous designation, kept until it leaves the
    /// battlefield (a new object then, 400.7); not a copiable value, and
    /// kept if it loses its abilities.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub monstrous: bool,
    /// Rules 701.54a-b: the player whose Ring-bearer it is, until another
    /// creature becomes theirs, another player gains control of it, or it
    /// leaves the battlefield (a new object then, 400.7); not a copiable
    /// value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ring_bearer_of: Option<PlayerId>,
    /// Rule 702.104b: tribute was paid as it entered (an opponent put the
    /// counters on it); "if tribute wasn't paid" is its absence.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub tribute_paid: bool,
    /// Rule 702.103b: a bestowed Aura spell, or the bestowed Aura it became
    /// (an Aura enchantment with enchant creature, not a creature, while
    /// it's set: `mechanics::bestow`); 702.103e-g say when it ceases.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub bestowed: bool,
    /// Rule 702.140a: it's a mutating creature spell (`mechanics::mutate`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub mutating: bool,
    /// Rule 731.2: the cards and tokens that represent this merged
    /// permanent (`mechanics::merge`), which its `card` is made of; none for
    /// one that hasn't merged with anything.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub merged: Option<Box<crate::mechanics::merge::MergedPermanent>>,
    /// Rule 720.3b: the solved designation (a Case's, though any permanent
    /// can have one), kept until it leaves the battlefield (a new object
    /// then, 400.7); neither an ability nor a copiable value.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub solved: bool,
    /// Rule 702.171b: the saddled designation, kept until the end of the
    /// turn (cleanup, 514.2) or until it leaves the battlefield (a new
    /// object then, 400.7); not a copiable value.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub saddled: bool,
    /// Rule 702.171c: the creatures tapped to pay its saddle costs this
    /// turn ("creatures that saddled it this turn").
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub saddled_by: Vec<ObjectId>,
    /// Rule 111.1: for a token, the object whose spell or ability created
    /// it, by the id it had then ("the number of slime counters on Gutter
    /// Grime": that object, and nothing once it has left the battlefield,
    /// 400.7; `SourceRelation::CreatedIt`). Not a copiable value (what a
    /// copy of the token names, 201.5a, is in the ability itself).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_by: Option<ObjectId>,
    /// Rule 702.95b: the creature this one is paired with by a soulbond
    /// ability, and the player who controlled that ability (702.95a: they
    /// stay paired for as long as both remain creatures on the battlefield
    /// under that player's control; 702.95e, `mechanics::soulbond`). Set on
    /// both creatures; not a copiable value, and a new object has none
    /// (400.7).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paired: Option<Pairing>,
    /// Rule 717.2b: the level designation (a Class's, though any permanent
    /// can have one; it isn't copiable and stays if the permanent stops
    /// being a Class). `None` means no level, treated as level 1 (717.2d).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub class_level: Option<u32>,
    /// Rules 709.5c-d: the unlocked designations of a permanent with a
    /// shared type line (a Room): which of its halves ("doors", 709.5j)
    /// are unlocked, in order, each at most once. Not copiable; a new
    /// object has none (400.7), except the half cast as the spell it was
    /// (709.5d). See `mechanics::room`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unlocked: Vec<crate::card::SplitHalf>,
    /// Rules 702.99b-c: the cards in exile encoded on this permanent (by
    /// cipher), each giving it the encoded card's trigger while it stays
    /// on the battlefield and the card stays in exile (an id no longer in
    /// exile is no card). A new object has none (400.7). See
    /// `mechanics::cipher`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub encoded: Vec<ObjectId>,
    /// Rules 702.55a-b: the object this card (in exile) haunts: the one
    /// its haunt ability targeted, whatever it is now ("the creature it
    /// haunts", `SourceRelation::HauntedByIt`). A new object has none
    /// (400.7). See `mechanics::haunt`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub haunting: Option<ObjectId>,
    /// Rule 702.82b: the permanents this permanent devoured (sacrificed by
    /// its devour ability as it entered), each as it last existed on the
    /// battlefield (603.10a; `Quantity::Devoured`). A new object has none
    /// (400.7). See `mechanics::devour`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub devoured: Vec<crate::event::LastKnown>,
    /// Rules 601.2b / 601.2h: how the costs of the spell this is (or was)
    /// were paid, for "if its [keyword] cost was paid"; carried from the
    /// spell to the permanent it becomes (400.7d) and to copies of the
    /// spell (707.10: a copy copies the choices made for its costs).
    #[serde(default, skip_serializing_if = "CostsPaid::is_empty")]
    pub costs_paid: CostsPaid,
    /// Rules 506.3a / 508.4: this card enters the battlefield tapped and
    /// attacking this player or planeswalker (a permanent spell whose sneak
    /// cost was paid, 702.190b; ninjutsu, 702.49c: the same one the
    /// returned creature was attacking). A noncreature permanent enters
    /// tapped but isn't attacking (506.3a).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enters_attacking: Option<AttackTarget>,
    /// Rules 701.27g / 712.15: how many times this permanent has
    /// transformed since it became this object (transforming doesn't make
    /// it a new object), so an ability of it can tell whether it
    /// transformed after the ability was put on the stack.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub transformations: u32,
    /// Only in last known information (`GameState::last_known`): the Auras
    /// and Equipment attached to this permanent as it left the battlefield
    /// (rules 301.5, 303.4), as they were then, for "a modified creature
    /// leaves" and "equipped" judged as it last existed (700.9, 603.10a).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attachments_when_left: Vec<crate::event::LastKnown>,
    /// Only in last known information: the ids those `attachments_when_left`
    /// had on the battlefield, in the same order: an Equipment that stayed
    /// there is still that object ("an Equipment that was attached to [it]",
    /// rule 603.10a; `SourceRelation::WasAttachedToIt`), and an Aura put
    /// into a graveyard is found by it (400.7f). (In older saves, only those
    /// that stayed.)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attachment_ids_when_left: Vec<ObjectId>,
    /// Rules 701.20a / 701.20e / 406.3: the players who may see this object
    /// beyond those who may by default (see `GameState::visible_to`),
    /// because an effect revealed it or let them look at it, and until
    /// when. Empty for almost every object.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub revealed: Vec<crate::visibility::Reveal>,
    /// The players who know which card this library card is, beyond those
    /// who may see it (`GameState::knows`): they looked at it, saw it
    /// revealed, or saw it before it was put into the library, and it has
    /// stayed in that library since without being shuffled (rules 401.2,
    /// 701.20d, 701.20e, 400.7). No rule tracks this — the rules don't
    /// forbid remembering what you saw — so it gives no permission to look
    /// (`GameState::visible_to` ignores it) and the engine never reads it
    /// to play the game: it only shows the cards in the player's view
    /// (`GameState::view_for`), a client convenience. Empty for almost
    /// every object; always empty outside a library.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub known_to: Vec<PlayerId>,
    /// Rule 702.26b: how this permanent phased out, while it's phased out
    /// (`Zone::PhasedOut`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phased_out: Option<PhasedOut>,
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

/// Rules 118.8 / 601.2b: the choices made for a spell's additional costs
/// that its abilities may ask about later (the alternative cost paid is
/// `GameObject::alternative_cost_paid`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct CostsPaid {
    /// Rule 118.8b: its optional additional cost ("As an additional cost to
    /// cast this spell, you may [cost]", `Ability::OptionalAdditionalCost`)
    /// was paid.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub optional_additional: bool,
    /// Rules 118.8 / 601.2b: which option of its additional cost with
    /// several (`Cost::OneOf`) was paid, by position
    /// (`Condition::CostOptionPaid`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub option: Option<usize>,
    /// Rules 702.174a / 702.174k: the opponent its gift was promised to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gift: Option<PlayerId>,
    /// The permanent returned to its owner's hand to pay its cost (sneak
    /// 702.190a, web-slinging 702.188a), by its id on the battlefield: "the
    /// returned creature", judged by last known information (608.2h).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub returned: Option<ObjectId>,
    /// Rule 702.194b: it was cast using teamwork (its caster declared the
    /// intention to pay its teamwork cost).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub teamwork: bool,
    /// Rules 601.2b / 118.8: the object chosen for its "choose [filter]"
    /// cost, or beheld for its behold cost (701.4a: "the creature you chose
    /// or the card you revealed"; `Objects::ChosenForCost`), by its id
    /// then: judged as it is or last existed (608.2h).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chosen: Option<ObjectId>,
    /// Rules 702.175a-b: which of its offspring costs were paid, bit `i`
    /// for the `i`-th offspring ability.
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub offspring: u32,
    /// Rule 702.51c: the creatures that convoked it (tapped to pay for mana
    /// in its total cost with convoke), by their ids on the battlefield.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub convoked: Vec<ObjectId>,
    /// Rules 107.4f / 601.2h: how many Phyrexian mana symbols of its total
    /// cost its caster paid with life (`Payment::phyrexian_life`), for
    /// compleated (702.150a).
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub phyrexian_life: u32,
    /// Rules 702.33c-d: how many times it was kicked: each kicker cost
    /// paid counts once, a multikicker cost once for each time it was paid
    /// (`Quantity::TimesKicked`).
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub times_kicked: u32,
    /// Rule 118.8: how many times each of its additional costs that may be
    /// paid any number of times was paid, by its position
    /// (`Quantity::TimesPaid`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub repeatable: Vec<u32>,
    /// Rules 601.2h / 400.7d: the permanents sacrificed to pay its costs, by
    /// their ids on the battlefield (`Objects::SacrificedForCost`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sacrificed: Vec<ObjectId>,
    /// Rules 601.2h / 400.7j: the cards discarded to pay its costs, by their
    /// ids after the discard (`Objects::DiscardedForCost`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub discarded: Vec<ObjectId>,
    /// Rule 702.27a: its buyback cost was paid.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub buyback: bool,
    /// Rules 118.8 / 601.2b: the mana paid for each permanent's "you may
    /// pay any amount of mana" cost (`StaticAbility::OptionalManaForCounters`),
    /// by that permanent's id: the counters it enters with (614.1c).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mana_for_counters: Vec<(ObjectId, u32)>,
}

fn is_zero_u32(n: &u32) -> bool {
    *n == 0
}

impl CostsPaid {
    pub fn is_empty(&self) -> bool {
        *self == CostsPaid::default()
    }
}

impl GameObject {
    /// The id it had in the zone it came from (rule 400.7), to go back from
    /// what it is to what it was. To tell whether it's what a known object
    /// became, ask [`Self::came_from`].
    pub fn former_id(&self) -> Option<ObjectId> {
        crate::lookups::note_former_id(self.id);
        self.previous_id
    }
    /// Whether it's the object that the one with the id `was` became by
    /// moving once (rule 400.7).
    pub fn came_from(&self, was: ObjectId) -> bool {
        self.previous_id == Some(was)
    }

    pub fn name(&self) -> &str {
        &self.card.name
    }

    /// Rule 607.2d: a card name is chosen for it.
    pub(crate) fn choose_name(&mut self, name: String) {
        self.earlier_chosen_names
            .extend(self.chosen_name.replace(name));
    }

    /// Rule 607.2d: every card name chosen for it so far, in order.
    pub fn names_chosen(&self) -> impl Iterator<Item = &String> {
        self.earlier_chosen_names
            .iter()
            .chain(&self.chosen_name)
            .chain(&self.second_chosen_name)
    }

    pub fn counter(&self, kind: &CounterKind) -> u32 {
        self.counters.get(kind).copied().unwrap_or(0)
    }

    /// Rules 202.3 / 202.3e: its mana value, `card` being its
    /// characteristics: each X in its mana cost is the number chosen for it
    /// while it's on the stack, 0 anywhere else.
    pub(crate) fn mana_value_as(&self, card: &CardDefinition) -> u32 {
        let x = if self.zone == Zone::Stack {
            self.x * card.mana_cost.as_ref().map_or(0, |c| c.x_count())
        } else {
            0
        };
        card.mana_value() + x
    }

    /// Rule 702.33f: the kicker costs paid for the spell it was, as a bit
    /// set (bit 0 alone when it was kicked with its only kicker).
    pub fn kickers_paid(&self) -> u32 {
        if self.kicked_with != 0 {
            self.kicked_with
        } else {
            u32::from(self.kicked)
        }
    }

    /// Rule 613.7c: the timestamp of this object's counters of `kind`.
    pub fn counter_timestamp(&self, kind: &CounterKind) -> u64 {
        self.counter_timestamps
            .get(kind)
            .copied()
            .unwrap_or(self.timestamp)
    }

    /// Rule 113.6g: whether this is a spell with a static ability that says it
    /// works while the spell is on the stack (`Ability::works_on_the_stack`).
    pub(crate) fn has_static_working_on_the_stack(&self) -> bool {
        self.zone == Zone::Stack
            && self
                .card
                .abilities
                .iter()
                .any(crate::ability::Ability::works_on_the_stack)
    }

    /// Rules 114.1 / 114.3: an emblem without a name, which is any but The
    /// Ring (701.54c).
    pub(crate) fn is_nameless_emblem(&self) -> bool {
        self.zone == Zone::Command
            && !self.gives_player_abilities
            && self.card.types.is_empty()
            && self.card.name == EMBLEM
    }

    /// A card in the command zone whose abilities don't function there
    /// unless they say so (rules 113.6b, 408.1, 903.6): not an emblem or
    /// the holder of a player's abilities, which aren't cards, nor a dungeon
    /// (309.2c), whose abilities do.
    pub(crate) fn is_card_in_command_zone(&self) -> bool {
        self.zone == Zone::Command
            && !self.card.types.is_empty()
            && !self.card.has_type(crate::card::CardType::Dungeon)
    }

    /// Rule 113.6b: whether `a`, a static ability of this object, one of
    /// `GameState::static_sources`, functions where the object is.
    pub(crate) fn static_functions_here(&self, a: &crate::ability::Ability) -> bool {
        !self.is_card_in_command_zone() || a.works_in_command_zone()
    }

    /// Whether a static ability matching `pred` is printed on it, or on what
    /// it's a copy of, or something printed there gives one.
    pub(crate) fn lists_static(&self, pred: crate::ability::AsksStatic) -> bool {
        self.card.lists_static(pred)
            || self
                .chosen_copy_values
                .as_ref()
                .is_some_and(|v| v.lists_static(pred))
            // Rule 708.2: what it is face down may have some of its own.
            || (self.face_down_as.is_some() && self.values_after_layer_1().lists_static(pred))
    }

    pub fn is_on_battlefield(&self) -> bool {
        self.zone == Zone::Battlefield
    }

    pub fn is_attacking(&self) -> bool {
        self.attacking.is_some()
    }

    pub fn is_blocking(&self) -> bool {
        !self.blocking.is_empty()
    }

    pub fn in_combat(&self) -> bool {
        self.is_attacking() || self.is_blocking()
    }
}

/// Serializes a map keyed by `CounterKind` as a JSON object keyed by
/// `CounterKind::key`.
pub(crate) mod counter_map {
    use super::CounterKind;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use std::collections::BTreeMap;

    pub fn serialize<S: Serializer, V: Serialize>(
        map: &BTreeMap<CounterKind, V>,
        s: S,
    ) -> Result<S::Ok, S::Error> {
        s.collect_map(map.iter().map(|(k, v)| (k.key(), v)))
    }

    pub fn deserialize<'de, D: Deserializer<'de>, V: Deserialize<'de>>(
        d: D,
    ) -> Result<BTreeMap<CounterKind, V>, D::Error> {
        let raw = BTreeMap::<String, V>::deserialize(d)?;
        Ok(raw
            .into_iter()
            .map(|(k, v)| (CounterKind::from_key(&k), v))
            .collect())
    }
}
