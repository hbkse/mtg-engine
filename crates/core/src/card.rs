//! Card definitions (rules 200-213): the printed characteristics of a card,
//! independent of any particular game. Rule 108.1: a card's wording is its
//! Oracle text, which each definition quotes.
//!
//! Rules embodied here:
//! - 200.1 / 109.3 / 108.2: the parts of a card that are characteristics:
//!   name, mana cost, color, types, subtypes, supertypes, abilities, power,
//!   toughness, loyalty. 201.2: names are the English names.
//! - 110.3 / 112.3 / 613.1: an object's characteristics start from the printed
//!   card; modifications are computed in `GameState`, never stored here.
//! - 205.1 / 205.2 / 205.2a / 300.1: card types (`CardType`); 205.2b / 300.2:
//!   an object may have several; 205.3a-c: subtypes, single words after the
//!   dash, belonging to the card's types (land types 205.3i, creature types
//!   205.3m); 205.4a-b: supertypes (`Supertype`), 205.4c basic lands, 205.4d
//!   legendary (the legend rule in state-based actions), 205.4f world,
//!   205.4g snow (`Supertype`).
//! - 200.2 / 200.3: the parts of a card that are characteristics are the
//!   only parts a token or copy has; 205.2c: tokens and copies have card
//!   types though they aren't cards (`creature_token`, `artifact_token`).
//! - 201.2a: two objects have the same name if they share a name; an
//!   object with no name (an unknown card) shares it with nothing
//!   (`has_name`, `shares_name_with`).
//! - 204.1 / 204.2 / 202.2e: a color indicator makes the object each color
//!   it shows (`with_color_indicator`).
//! - 301.3: artifact subtypes (Equipment, Vehicle, Food, ...) are listed
//!   after the dash like any subtype.
//! - 208.1: creature cards have printed power and toughness; 208.3:
//!   noncreature permanents have none; 209.1 / 306.5: planeswalkers have
//!   printed loyalty, and only planeswalkers have loyalty.
//! - 110.4 / 110.4a-b: permanent types and "permanent card" (`is_permanent_card`);
//!   304.4 / 307.4: instants and sorceries never enter the battlefield.
//! - 301.1-301.4, 302.1-302.3, 303.1-303.3, 304.1-304.3, 305.5-305.6, 305.8,
//!   306.1-306.3, 307.1-307.3: the seven card types in play here, their
//!   timing (all sorcery-speed except instants) and subtypes. 305.6: the basic
//!   land types and their intrinsic mana abilities (`basic_land`).
//! - 111.1 / 111.3 / 111.4: a token's characteristics are set by the effect
//!   that creates it, including name and subtypes (`creature_token`,
//!   `artifact_token`); 111.10: predefined tokens such as Food and
//!   the Clue (111.10f) are in the token store.
//! - 113.1a: abilities are characteristics of the object; 113.2c: an object may
//!   have several; 113.3 / 113.3a-d: spell, activated, triggered and static
//!   abilities (`Ability`); 113.2b: an additional cost like kicker is an
//!   ability of the card.
//! - 723.1 / 723.2 / 723.2a: a preparation card's inset frame is its
//!   "prepare spell", alternative characteristics kept alongside its normal
//!   ones (`prepare_spell`, `with_prepare_spell`); 723.2b: they're part of
//!   its copiable values, so a copy of the card has them too; 723.2c /
//!   723.4: it's still one card, with only its normal characteristics in
//!   every zone (the prepare spell is used only by the copy a prepared
//!   permanent makes, rule 723.3c).
//! - 716.2 / 721.2: an adventurer card's inset frame is its Adventure, an
//!   omen card's its Omen: alternative characteristics kept alongside its
//!   normal ones (`inset_spell`, `with_adventure` in `mechanics::adventure`,
//!   `with_omen` in `mechanics::omen`); 716.2b / 721.2b: they're part of
//!   its copiable values; 716.2c / 721.2c: it's still one card.
//! - 709.1 / 709.2: a split card has two halves on one card, and is one
//!   card (`split`, `SplitCard`; Rooms are built in `mechanics::room`).
//!   709.4a: it has two names, and has a name if either is it (`names`,
//!   `has_name`).
//! - 719.2 / 719.2a: a prototype card's second set of mana cost, power and
//!   toughness (`prototype`, `with_prototype` in `mechanics::prototype`),
//!   part of its copiable values.

use crate::ability::{Ability, Keyword, SpellAbility, SpellMode};
use crate::effect::Effect;
use crate::error::InvalidAction;
use crate::mana::{Color, ManaCost, ManaType};
use crate::target::{ObjectFilter, TargetSpec};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::fmt;

/// The identity of a card: Scryfall's `oracle_id`, shared by every printing
/// of the same Oracle card in every set, frame and language. Names are only
/// labels; two objects are "the same card" when their oracle ids match.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, schemars::JsonSchema)]
#[serde(transparent)]
// A name.
#[derive(mtg_engine_derive::Walk)]
#[walk(skip)]
pub struct OracleId(Cow<'static, str>);

// It serializes as its string, through a newtype struct named `OracleId`
// (which JSON writes as the string itself), so that
// `CardDefinition::references` finds every oracle id a definition holds.
impl Serialize for OracleId {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_newtype_struct(crate::card_table::ORACLE_ID, self.as_str())
    }
}

impl OracleId {
    pub const fn from_static(id: &'static str) -> Self {
        OracleId(Cow::Borrowed(id))
    }

    pub fn new(id: impl Into<String>) -> Self {
        OracleId(Cow::Owned(id.into()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for OracleId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<&'static str> for OracleId {
    fn from(id: &'static str) -> Self {
        OracleId::from_static(id)
    }
}

#[derive(
    Copy,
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
pub enum CardType {
    Artifact,
    Battle,
    Creature,
    /// Rule 309.1: a dungeon card (nontraditional: `mechanics::dungeon`).
    /// Not in `ALL`, the types a card in a deck has.
    Dungeon,
    Enchantment,
    Instant,
    /// Rules 300.2b / 308.1: a kindred card always has another card type,
    /// whose rules it's cast and resolves by; 308.2: its subtypes are
    /// creature types.
    Kindred,
    Land,
    Planeswalker,
    Sorcery,
}

impl CardType {
    /// Rule 110.4: the six permanent types.
    pub const PERMANENT_TYPES: [CardType; 6] = [
        CardType::Artifact,
        CardType::Battle,
        CardType::Creature,
        CardType::Enchantment,
        CardType::Land,
        CardType::Planeswalker,
    ];

    pub fn is_permanent_type(self) -> bool {
        Self::PERMANENT_TYPES.contains(&self)
    }

    /// Rule 205.2a: every card type.
    pub const ALL: [CardType; 9] = [
        CardType::Artifact,
        CardType::Battle,
        CardType::Creature,
        CardType::Enchantment,
        CardType::Instant,
        CardType::Kindred,
        CardType::Land,
        CardType::Planeswalker,
        CardType::Sorcery,
    ];

    /// The card type with this name ("Artifact"), in any case.
    pub fn named(name: &str) -> Option<CardType> {
        Self::ALL
            .into_iter()
            .chain([CardType::Dungeon])
            .find(|t| format!("{t:?}").eq_ignore_ascii_case(name.trim()))
    }
}

/// Rule 205.4: supertypes (205.4a), printed before the card types.
#[derive(
    Copy,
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
pub enum Supertype {
    Basic,
    Legendary,
    /// Rule 205.4f: subject to the "world rule" (704.5k).
    World,
    /// Rule 205.4g: a snow permanent; anything else is nonsnow.
    Snow,
}

/// A printing of a card: the set and collector number Scryfall knows it by.
/// It isn't a characteristic (rule 109.3) and the rules never read it; every
/// printing of a card shares one oracle id and one definition. Clients use it
/// to show that printing's image.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Printing {
    pub set: String,
    pub collector_number: String,
}

/// The printed characteristics of a card (rule 109.3) plus its abilities.
///
/// Objects in a game carry a copy of their definition; the *current*
/// characteristics of an object (after counters and continuous effects) are
/// computed by `GameState`, never stored here.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
// A card (a token to create) speaks of itself, not of what names it.
#[derive(mtg_engine_derive::Walk)]
#[walk(skip)]
pub struct CardDefinition {
    /// Scryfall's oracle id: a card's, or a token's (Scryfall's token oracle
    /// id, `cards::token_ids`). `None` only for a token with no Scryfall
    /// counterpart and for ad-hoc test cards; every registered card and
    /// every token in `cards::tokens` has one.
    pub oracle_id: Option<OracleId>,
    pub name: String,
    /// `None` for objects with no mana cost (lands, most tokens).
    pub mana_cost: Option<ManaCost>,
    pub colors: Vec<Color>,
    pub supertypes: Vec<Supertype>,
    pub types: Vec<CardType>,
    pub subtypes: Vec<String>,
    pub power: Option<i32>,
    pub toughness: Option<i32>,
    pub loyalty: Option<u32>,
    /// Rules 310.4 / 310.4a: a battle's printed defense (only battles have
    /// defense); on the battlefield its defense is its defense counters
    /// (310.4c).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defense: Option<u32>,
    pub abilities: crate::shared::Shared<Vec<Ability>>,
    /// Rule 111: tokens cease to exist outside the battlefield; 108.2b: a
    /// token isn't a card.
    pub is_token: bool,
    /// A card whose identity isn't known (see `CardDefinition::unknown`).
    #[serde(default)]
    pub unknown: bool,
    /// Which printing this copy of the card is, when someone chose one (a
    /// deck or a scenario built from a set). `None` in the registry. A token
    /// a card makes carries the printing of the maker's set's token set when
    /// that prints it (`cards::tokens::made_in`). Copies of the card carry it
    /// along, so a token copy shows the original's art.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub printing: Option<Printing>,
    /// Rules 723.2 / 723.2a: the alternative characteristics of a
    /// preparation card's inset frame (its "prepare spell"), which only a
    /// copy made as the permanent becomes prepared uses (723.3, 723.3c).
    /// Rule 723.2b: part of the copiable values.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prepare_spell: Option<Box<CardDefinition>>,
    /// Rules 723.3c-d: these characteristics are a prepare spell's (the copy
    /// cast from exile, or a copy of that spell): it's "a prepared spell".
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_prepare_spell: bool,
    /// Rules 716.2 / 716.2b / 721.2 / 721.2b: the alternative
    /// characteristics of the spell in the card's inset frame: an
    /// adventurer card's Adventure or an omen card's Omen (which one is
    /// its spell type, 205.3k), part of the copiable values; a spell cast
    /// as one has only these (716.3b, 721.3b).
    #[serde(default, skip_serializing_if = "Option::is_none", alias = "adventure")]
    pub inset_spell: Option<Box<CardDefinition>>,
    /// Rules 716.3b-c / 721.3b-c: these characteristics are an inset
    /// spell's: the spell (or a copy of it) was cast as an Adventure or as
    /// an Omen (`is_adventure`, `is_omen`).
    #[serde(
        default,
        skip_serializing_if = "std::ops::Not::not",
        alias = "is_adventure"
    )]
    pub is_inset_spell: bool,
    /// Rule 712.1: this is one face of a double-faced card, which says
    /// what kind it is, which face this is, and what the other face is
    /// (712.6: each face has its own set of characteristics). A game
    /// object's `card` is the face that's up (see `crate::mechanics::
    /// double_faced`). `None` for a single-faced card, and for a copy of a
    /// double-faced permanent that isn't a token (707.8: only the face
    /// that's up is copied).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub double_faced: Option<Box<DoubleFaced>>,
    /// Rule 710.1: this is one half of a flip card, which says which half
    /// this is and what the other one is, both part of the copiable values
    /// (707.3's Tomoya example). A game object's `card` is the half whose
    /// characteristics it has (710.2; see `crate::mechanics::flip`). `None`
    /// for every other card.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flip: Option<Box<FlipCard>>,
    /// Rules 205.3m / 702.73a: it is every creature type (a changeling's
    /// characteristic-defining ability, or an effect: "is all creature
    /// types"), besides the creature types listed in `subtypes`. Set by the
    /// layer system (613.1d, layer 4), never printed: a card with changeling
    /// has the keyword instead.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub all_creature_types: bool,
    /// Rule 201.2a: "has all names of nonlegendary creature cards in
    /// addition to its name": the names besides `name` it has, those of
    /// every nonlegendary creature card in the Oracle card reference
    /// (`registry::is_nonlegendary_creature_name`). Set by the layer system,
    /// never printed.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub all_nonlegendary_creature_names: bool,
    /// Rules 709.1 / 709.5b: the two halves of a split card (each with its
    /// own name, mana cost and rules text), part of the copiable values
    /// even on the stack. The other fields are the characteristics the
    /// object has where it is: both halves combined (709.4), only the half
    /// cast (709.3b), or a Room permanent's unlocked halves (709.5); see
    /// `mechanics::room`. `None` for every other card.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub split: Option<Box<SplitCard>>,
    /// Rules 702.160a / 719.2 / 719.2a: a prototype card's second set of
    /// mana cost, power and toughness (`mechanics::prototype`), part of the
    /// copiable values; `None` for every other card.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prototype: Option<Box<crate::mechanics::prototype::Prototype>>,
    /// Rules 719.3b-d: these characteristics are a prototyped spell's or
    /// permanent's (or a copy's of one): the mana cost, power, toughness and
    /// colors are the prototype's (`CardDefinition::prototyped`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_prototyped: bool,
    /// Rules 713.1 / 701.42: this is a meld card's front face, the
    /// combined back face of a meld pair, or (computed by the layer system
    /// only) that back face as a melded permanent. See [`Meld`] and
    /// `crate::mechanics::meld`. `None` for every other card.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meld: Option<Box<Meld>>,
    /// Rule 309.4: a dungeon's rooms, in order (its room abilities are its
    /// triggered abilities, one per room, in the same order).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rooms: Vec<crate::mechanics::dungeon::DungeonRoom>,
    /// Rule 207.5: "as you create your deck, circle two of the colors
    /// below": the ones circled on this copy of the card, considered printed
    /// on it, so a copy of it has them too (707.2). None on a card whose
    /// deck didn't say (`with_circled_colors`, `registry::deck`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub circled_colors: Vec<Color>,
}

/// Rule 713.1: what a definition is in a meld pair (see
/// `crate::mechanics::meld`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub enum Meld {
    /// Rules 713.1 / 701.42b: the front face of a meld card: it melds with
    /// the card `partner` (its counterpart in the pair) into the combined
    /// back face `melds_into`.
    Front {
        partner: OracleId,
        melds_into: OracleId,
    },
    /// Rules 713.1a-b: the combined back face of a meld pair, its own card
    /// in the registry: used only for the characteristics of the melded
    /// permanent the cards `fronts` become (it can't be cast, put in a
    /// deck or put anywhere on its own).
    BackFace { fronts: [OracleId; 2] },
    /// Rules 713.5c / 202.3c: the characteristics of a melded permanent (the
    /// combined back face, as the layer system computes them for the
    /// permanent its two cards represent): its mana value is the sum of
    /// its front faces' mana values. Never printed, and never part of the
    /// copiable values (a copy of a melded permanent has mana value 0).
    Melded { mana_value: u32 },
}

/// Rules 709.1 / 709.3: the two halves of a split card.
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
pub enum SplitHalf {
    Left,
    Right,
}

impl SplitHalf {
    pub const BOTH: [SplitHalf; 2] = [SplitHalf::Left, SplitHalf::Right];

    /// The other half.
    pub fn other(self) -> SplitHalf {
        match self {
            SplitHalf::Left => SplitHalf::Right,
            SplitHalf::Right => SplitHalf::Left,
        }
    }
}

/// Rules 709.1 / 709.5b: a split card's halves, each a set of
/// characteristics of its own (its name, mana cost and rules text; the
/// shared type line of a Room, 709.5a, on both).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct SplitCard {
    pub left: CardDefinition,
    pub right: CardDefinition,
    /// Rules 709.3 / 709.3b: the characteristics are only this half's: the
    /// spell (or a copy of it) was cast as this half.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cast: Option<SplitHalf>,
    /// Rules 702.102a-b / 709.4d: the spell is a fused split spell, both
    /// halves cast together (`mechanics::fuse`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub fused: bool,
}

impl SplitCard {
    pub fn half(&self, half: SplitHalf) -> &CardDefinition {
        match half {
            SplitHalf::Left => &self.left,
            SplitHalf::Right => &self.right,
        }
    }

    pub fn half_mut(&mut self, half: SplitHalf) -> &mut CardDefinition {
        match half {
            SplitHalf::Left => &mut self.left,
            SplitHalf::Right => &mut self.right,
        }
    }
}

/// Rules 712.2 / 712.3: the two kinds of double-faced cards that aren't
/// meld cards.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, schemars::JsonSchema)]
pub enum DoubleFacedKind {
    /// Rule 712.2: a nonmodal ("transforming") double-faced card: cast and
    /// put onto the battlefield front face up, and turned over by
    /// transforming (701.27); its back face has no mana cost of its own
    /// (712.6d).
    Transforming,
    /// Rule 712.3: a modal double-faced card: either face may be cast
    /// (712.8b); it may still have abilities that transform it.
    Modal,
}

/// Rule 710.1: the half of a flip card a `CardDefinition` isn't.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct FlipCard {
    /// Rule 710.1b: the definition this belongs to is the bottom half, the
    /// alternative characteristics (and `other_half` the top one).
    pub flipped: bool,
    /// The other half's characteristics; its own `flip` is `None`.
    pub other_half: CardDefinition,
}

/// Rule 712.1: the face of a double-faced card a `CardDefinition` isn't.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct DoubleFaced {
    pub kind: DoubleFacedKind,
    /// Rules 712.2b / 712.3b: the definition this belongs to is the back
    /// face (and `other_face` the front face).
    pub back: bool,
    /// The other face's characteristics (rule 712.6); its own
    /// `double_faced` is `None`.
    pub other_face: CardDefinition,
}

/// Rule 111.4: the name of a token called `name` with these subtypes. The
/// effect creating it either names it ("a token named Mowu"), or doesn't, and
/// then it's called by its subtypes alone (as Scryfall does): its name is
/// those plus the word "Token" ("Goblin Soldier Token").
pub fn token_name(name: &str, subtypes: &[impl AsRef<str>]) -> String {
    let words: Vec<&str> = subtypes.iter().map(AsRef::as_ref).collect();
    if !words.is_empty() && name == words.join(" ") {
        format!("{name} Token")
    } else {
        name.to_string()
    }
}

impl CardDefinition {
    /// Whether a static ability matching `pred` is printed on it, any half of
    /// it (rules 709, 710), or something printed there gives one.
    pub(crate) fn lists_static(
        &self,
        pred: impl Fn(&crate::ability::StaticAbility) -> bool + Copy,
    ) -> bool {
        let says = |c: &CardDefinition| c.abilities.iter().any(|a| a.says_static(pred));
        let halves = self.split.iter();
        says(self)
            || halves
                .flat_map(|split| SplitHalf::BOTH.map(|h| split.half(h)))
                .any(says)
            || self.flip.as_ref().is_some_and(|f| says(&f.other_half))
    }

    pub(crate) fn base(
        oracle_id: Option<OracleId>,
        name: &str,
        mana_cost: Option<ManaCost>,
        types: Vec<CardType>,
    ) -> Self {
        let colors = mana_cost.as_ref().map(ManaCost::colors).unwrap_or_default();
        CardDefinition {
            oracle_id,
            name: name.to_string(),
            mana_cost,
            colors,
            supertypes: vec![],
            types,
            subtypes: vec![],
            power: None,
            toughness: None,
            loyalty: None,
            defense: None,
            abilities: Default::default(),
            is_token: false,
            unknown: false,
            printing: None,
            prepare_spell: None,
            is_prepare_spell: false,
            double_faced: None,
            flip: None,
            inset_spell: None,
            is_inset_spell: false,
            all_creature_types: false,
            all_nonlegendary_creature_names: false,
            split: None,
            prototype: None,
            is_prototyped: false,
            meld: None,
            rooms: vec![],
            circled_colors: vec![],
        }
    }

    /// This card as a particular printing.
    pub fn with_printing(mut self, printing: Printing) -> Self {
        self.printing = Some(printing);
        self
    }

    /// A card whose identity isn't known: filler for the parts of a position
    /// nobody specified, such as the rest of a library in a prepared position. It has no
    /// name, cost, types or abilities, so no search or filter finds it and it
    /// can't be played or cast; drawing, milling and shuffling move it like
    /// any card. Clients show it face down.
    pub fn unknown() -> Self {
        let mut c = Self::base(None, crate::i18n::NAME_UNKNOWN_CARD, None, vec![]);
        c.unknown = true;
        c
    }

    /// An object with no characteristics at all: no name, mana cost,
    /// color, types or abilities (rule 406.3a: a card exiled face down).
    pub fn no_characteristics() -> Self {
        Self::base(None, "", None, vec![])
    }

    pub(crate) fn cost(text: &str) -> ManaCost {
        ManaCost::parse(text).unwrap_or_else(|e| panic!("bad mana cost in card definition: {e}"))
    }

    /// A printed mana cost; "" is none at all (rules 202.1b, 118.6: such a
    /// card can't be cast unless an effect lets it be cast without paying
    /// its mana cost), unlike "{0}".
    fn cost_or_none(text: &str) -> Option<ManaCost> {
        (!text.is_empty()).then(|| Self::cost(text))
    }

    pub fn creature(
        oracle_id: OracleId,
        name: &str,
        cost: &str,
        subtypes: &[&str],
        power: i32,
        toughness: i32,
    ) -> Self {
        let mut c = Self::base(
            Some(oracle_id),
            name,
            Self::cost_or_none(cost),
            vec![CardType::Creature],
        );
        c.subtypes = subtypes.iter().map(|s| s.to_string()).collect();
        c.power = Some(power);
        c.toughness = Some(toughness);
        c
    }

    pub fn instant(oracle_id: OracleId, name: &str, cost: &str) -> Self {
        Self::base(
            Some(oracle_id),
            name,
            Self::cost_or_none(cost),
            vec![CardType::Instant],
        )
    }

    pub fn sorcery(oracle_id: OracleId, name: &str, cost: &str) -> Self {
        Self::base(
            Some(oracle_id),
            name,
            Self::cost_or_none(cost),
            vec![CardType::Sorcery],
        )
    }

    /// A planeswalker with its printed loyalty (rule 306.5a).
    pub fn planeswalker(
        oracle_id: OracleId,
        name: &str,
        cost: &str,
        subtype: &str,
        loyalty: u32,
    ) -> Self {
        let mut c = Self::base(
            Some(oracle_id),
            name,
            Self::cost_or_none(cost),
            vec![CardType::Planeswalker],
        );
        c.subtypes = vec![subtype.to_string()];
        c.loyalty = Some(loyalty);
        c
    }

    /// Printed loyalty X (rules 306.5b / 107.3m): no printed loyalty
    /// number, and the planeswalker enters with X loyalty counters, X the
    /// value chosen for the spell it was (0 if it wasn't cast).
    pub fn with_loyalty_x(mut self) -> Self {
        self.loyalty = None;
        self.with_ability(Ability::Static(
            crate::ability::StaticAbility::EntersWithCounters {
                filter: ObjectFilter::attached_self(),
                counter: crate::object::CounterKind::Loyalty,
                count: crate::effect::Amount::X,
                condition: None,
            },
        ))
    }

    /// An Aura: "Enchant [filter]" (rules 303.4, 702.5, 702.5b).
    pub fn aura(oracle_id: OracleId, name: &str, cost: &str, enchant: ObjectFilter) -> Self {
        let mut c = Self::base(
            Some(oracle_id),
            name,
            Self::cost_or_none(cost),
            vec![CardType::Enchantment],
        );
        c.subtypes = vec!["Aura".to_string()];
        c.abilities.push(Ability::Enchant(enchant));
        c
    }

    /// An Equipment with its equip cost (rules 301.5, 702.6, 702.6b).
    pub fn equipment(oracle_id: OracleId, name: &str, cost: &str, equip: &str) -> Self {
        let mut c = Self::base(
            Some(oracle_id),
            name,
            Self::cost_or_none(cost),
            vec![CardType::Artifact],
        );
        c.subtypes = vec!["Equipment".to_string()];
        c.abilities.push(Ability::equip(equip));
        c
    }

    pub fn enchantment(oracle_id: OracleId, name: &str, cost: &str) -> Self {
        Self::base(
            Some(oracle_id),
            name,
            Self::cost_or_none(cost),
            vec![CardType::Enchantment],
        )
    }

    pub fn artifact(oracle_id: OracleId, name: &str, cost: &str) -> Self {
        Self::base(
            Some(oracle_id),
            name,
            Self::cost_or_none(cost),
            vec![CardType::Artifact],
        )
    }

    /// A nonbasic land (rule 305): no mana cost, abilities added by the caller.
    pub fn land(oracle_id: OracleId, name: &str) -> Self {
        Self::base(Some(oracle_id), name, None, vec![CardType::Land])
    }

    /// A noncreature artifact token such as Food or Treasure (rule 111.10),
    /// without an oracle id: the builder behind the token definitions in
    /// `cards::tokens`, where a token a card makes is defined once. Named as
    /// `token_name` says.
    pub fn artifact_token(name: &str, subtypes: &[&str]) -> Self {
        let name = &token_name(name, subtypes);
        let mut c = Self::base(None, name, None, vec![CardType::Artifact]);
        c.subtypes = subtypes.iter().map(|s| s.to_string()).collect();
        c.is_token = true;
        c
    }

    /// Rules 204.2 / 202.2e: a color indicator (printed left of the type
    /// line) makes the object each color it shows, in addition to any
    /// colors from its mana cost.
    pub fn with_color_indicator(mut self, colors: &[Color]) -> Self {
        for c in colors {
            if !self.colors.contains(c) {
                self.colors.push(*c);
            }
        }
        self.colors.sort();
        self
    }

    /// "[This] is colorless" (rules 604.3, 105.2c): a characteristic-
    /// defining ability that functions in every zone, so the definition
    /// itself has no color whatever its mana cost says; later
    /// color-changing effects apply after it (613.3). Devoid
    /// (`CardDefinition::devoid`) is this plus its keyword.
    pub fn colorless(mut self) -> Self {
        self.colors.clear();
        self
    }

    /// Adds a supertype ("World Enchantment", "Snow Land").
    pub fn with_supertype(mut self, supertype: Supertype) -> Self {
        if !self.supertypes.contains(&supertype) {
            self.supertypes.push(supertype);
        }
        self
    }

    pub fn with_subtypes(mut self, subtypes: &[&str]) -> Self {
        self.subtypes = subtypes.iter().map(|s| s.to_string()).collect();
        self
    }

    /// A basic land with its intrinsic mana ability (rule 305.6).
    pub fn basic_land(oracle_id: OracleId, name: &str, mana: ManaType) -> Self {
        let mut c = Self::base(Some(oracle_id), name, None, vec![CardType::Land]);
        c.supertypes = vec![Supertype::Basic];
        c.subtypes = vec![name.to_string()];
        c.abilities = vec![Ability::tap_for_mana(mana)].into();
        c
    }

    /// A creature token, e.g. "a 1/1 white Cat creature token" (rule 111.4).
    /// Rule 111.6: once created it is a permanent like any other. Without an
    /// oracle id: the builder behind the token definitions in
    /// `cards::tokens`, where a token a card makes is defined once. Named as
    /// `token_name` says.
    pub fn creature_token(
        name: &str,
        colors: &[Color],
        subtypes: &[&str],
        power: i32,
        toughness: i32,
    ) -> Self {
        let name = &token_name(name, subtypes);
        let mut c = Self::base(None, name, None, vec![CardType::Creature]);
        c.colors = colors.to_vec();
        c.subtypes = subtypes.iter().map(|s| s.to_string()).collect();
        c.power = Some(power);
        c.toughness = Some(toughness);
        c.is_token = true;
        c
    }

    /// A `*` in the printed power and/or toughness (rule 208.2): the value
    /// comes from a characteristic-defining ability instead.
    pub fn star_pt(mut self, power: bool, toughness: bool) -> Self {
        if power {
            self.power = None;
        }
        if toughness {
            self.toughness = None;
        }
        self
    }

    /// Printed power and toughness on a noncreature (a Vehicle).
    pub fn with_pt(mut self, power: i32, toughness: i32) -> Self {
        self.power = Some(power);
        self.toughness = Some(toughness);
        self
    }

    /// Adds a card type ("Artifact Creature").
    pub fn also_type(mut self, t: CardType) -> Self {
        self.types.push(t);
        self.types.sort();
        self
    }

    pub fn legendary(mut self) -> Self {
        self.supertypes.push(Supertype::Legendary);
        self
    }

    /// With these colors circled on it (rule 207.5).
    pub fn with_circled_colors(mut self, colors: &[Color]) -> Self {
        self.circled_colors = colors.to_vec();
        self
    }

    pub fn with_ability(mut self, ability: Ability) -> Self {
        self.abilities.push(ability);
        self
    }

    /// The combinations of "as this enters, choose two abilities from
    /// among ..." (rule 607.2d; `Ability::as_enters_choose_abilities`).
    pub(crate) fn abilities_to_choose(&self) -> Option<&[Vec<crate::ability::Keyword>]> {
        self.abilities.iter().find_map(|a| match a {
            Ability::Static(crate::ability::StaticAbility::AsEntersChoose {
                abilities, ..
            }) if !abilities.is_empty() => Some(abilities.as_slice()),
            _ => None,
        })
    }

    pub fn with_keywords(mut self, keywords: &[Keyword]) -> Self {
        self.abilities
            .extend(keywords.iter().map(|k| Ability::Keyword(*k)));
        self
    }

    /// Sets the rules text of an instant or sorcery.
    pub fn spell(mut self, targets: Vec<TargetSpec>, effect: Effect) -> Self {
        self.abilities
            .push(Ability::Spell(SpellAbility::new(targets, effect)));
        self
    }

    /// Sets the modes of a modal instant or sorcery ("Choose one —").
    pub fn modal(mut self, modes: Vec<(Vec<TargetSpec>, Effect)>) -> Self {
        let modes = modes
            .into_iter()
            .map(|(targets, effect)| SpellMode::new(targets, effect))
            .collect();
        self.abilities
            .push(Ability::Spell(SpellAbility::modal(modes)));
        self
    }

    /// Rule 700.2i: "Choose up to `budget` {P} worth of modes. You may
    /// choose the same mode more than once." (700.2d): the modes, each
    /// `(pawprints, targets, effect)` with the number of {P} listed for it.
    pub fn pawprint_modes(
        mut self,
        budget: u32,
        modes: Vec<(u32, Vec<TargetSpec>, Effect)>,
    ) -> Self {
        let modes = modes
            .into_iter()
            .map(|(pawprints, targets, effect)| SpellMode {
                pawprints,
                ..SpellMode::new(targets, effect)
            })
            .collect();
        self.abilities.push(Ability::Spell(SpellAbility {
            same_mode_repeatable: true,
            pawprint_budget: Some(budget),
            ..SpellAbility::modal(modes)
        }));
        self
    }

    /// "Choose N —" (rule 700.2d), optionally "You may choose the same mode
    /// more than once."
    pub fn modal_choose(
        self,
        n: u32,
        same_mode_repeatable: bool,
        modes: Vec<(Vec<TargetSpec>, Effect)>,
    ) -> Self {
        let mut c = self.modal(modes);
        if let Some(Ability::Spell(spell)) = c.abilities.last_mut() {
            spell.choose = n;
            spell.same_mode_repeatable = same_mode_repeatable;
        }
        c
    }

    /// "Choose X —" (rules 700.2d, 107.3a), optionally "You may choose the
    /// same mode more than once."
    pub fn modal_choose_x(
        self,
        same_mode_repeatable: bool,
        modes: Vec<(Vec<TargetSpec>, Effect)>,
    ) -> Self {
        let mut c = self.modal(modes);
        if let Some(Ability::Spell(spell)) = c.abilities.last_mut() {
            spell.choose_x = true;
            spell.same_mode_repeatable = same_mode_repeatable;
        }
        c
    }

    /// Rule 700.2e: "An opponent chooses one —": the modes set by the last
    /// `modal` are chosen by the caster's opponent.
    pub fn modes_chosen_by_opponent(mut self) -> Self {
        if let Some(Ability::Spell(spell)) = self.abilities.last_mut() {
            spell.modes_chosen_by_opponent = true;
        }
        self
    }

    /// Rule 700.2d: "choose one or both" / "choose up to N": at least
    /// `min` of the modes the last `modal_choose` allows.
    pub fn choosing_at_least(mut self, min: u32) -> Self {
        if let Some(Ability::Spell(spell)) = self.abilities.last_mut() {
            spell.choose_min = Some(min);
        }
        self
    }

    /// After `modal`: "Choose one. If [condition], choose [N] instead" (rule
    /// 700.2d): when the condition holds as it's cast, from `min` to `max`
    /// modes ("choose both instead": 2 and 2; "choose one or more
    /// instead": 1 and the number of modes).
    pub fn choosing_more_if(
        mut self,
        condition: crate::effect::Condition,
        min: u32,
        max: u32,
    ) -> Self {
        if let Some(Ability::Spell(spell)) = self.abilities.last_mut() {
            spell.choose_more_if = Some((condition, max));
            spell.choose_more_min = (min < max).then_some(min);
        }
        self
    }

    /// "Choose one. If [condition], choose [N] instead" (rule 700.2d): the
    /// condition, and the fewest and most modes chosen when it holds.
    pub fn more_modes(&self) -> Option<(&crate::effect::Condition, u32, u32)> {
        self.spell_ability().and_then(|s| {
            s.choose_more_if
                .as_ref()
                .map(|(c, n)| (c, s.choose_more_min.unwrap_or(*n).min(*n), *n))
        })
    }

    /// Rule 700.2d: the targets of a spell that chooses several modes: each
    /// chosen mode's in order (a repeated mode's targets again, which may be
    /// the same or different ones). `more`: the condition of
    /// `SpellAbility::choose_more_if` holds, so that many are chosen
    /// (`more_modes`).
    pub fn cast_target_specs_for_modes(
        &self,
        modes: &[usize],
        more: bool,
    ) -> Result<Vec<TargetSpec>, InvalidAction> {
        let bad = |reason: crate::i18n::Message| InvalidAction::InvalidChoice { reason };
        let Some(spell) = self.spell_ability() else {
            return Err(bad(crate::i18n::msg!("errors-not-modal")));
        };
        // Rule 608.2c: the chosen modes are followed in the order written,
        // so they (and their targets) are given in that order.
        if modes.windows(2).any(|w| w[0] > w[1]) {
            return Err(bad(crate::i18n::msg!("errors-modes-in-order")));
        }
        // Rule 700.2i: any number of modes whose pawprints total at most
        // the budget (repeats as 700.2d allows).
        if let Some(budget) = spell.pawprint_budget {
            let mut total = 0;
            let mut specs = vec![];
            for (i, m) in modes.iter().enumerate() {
                let Some(mode) = spell.modes.get(*m) else {
                    return Err(bad(crate::i18n::msg!("errors-no-such-mode")));
                };
                if !spell.same_mode_repeatable && modes[..i].contains(m) {
                    return Err(bad(crate::i18n::msg!("errors-mode-twice")));
                }
                total += mode.pawprints;
                let mut mode_specs = mode.targets.clone();
                if let Some(first) = mode_specs.first_mut() {
                    first.separate_word = true;
                }
                for spec in &mut mode_specs {
                    spec.shift_target_indices(specs.len());
                }
                specs.extend(mode_specs);
            }
            if total > budget {
                return Err(bad(crate::i18n::msg!(
                    "errors-pawprint-budget",
                    budget = budget
                )));
            }
            return Ok(specs);
        }
        let more = more.then(|| self.more_modes()).flatten();
        let n = more.map_or(spell.choose.max(1), |(_, _, max)| max) as usize;
        // Rule 702.42a: all of them, for the entwine cost.
        // Rule 107.3a: or as many as the X chosen (`engine::casting` counts
        // them).
        let any_number = spell.choose_x || crate::mechanics::entwine::entwined(self, modes);
        if n < 2 && !any_number {
            return Err(bad(crate::i18n::msg!("errors-choose-one-mode")));
        }
        // Rule 700.2d: "choose one or both" / "choose up to N".
        let min = match more {
            Some((_, min, _)) => min as usize,
            None => spell.choose_min.map_or(n, |m| m as usize),
        };
        if !any_number && (modes.len() < min || modes.len() > n) {
            return Err(bad(if min == n {
                crate::i18n::msg!("errors-choose-n-modes", n = n)
            } else {
                crate::i18n::msg!("errors-choose-modes-range", min = min, max = n)
            }));
        }
        let mut seen = vec![];
        let mut specs = vec![];
        for m in modes {
            let Some(mode) = spell.modes.get(*m) else {
                return Err(bad(crate::i18n::msg!("errors-no-such-mode")));
            };
            if seen.contains(m) && !spell.same_mode_repeatable {
                return Err(bad(crate::i18n::msg!("errors-mode-twice")));
            }
            seen.push(*m);
            // Each mode's targets are a new instance of the word "target".
            let mut mode_specs = mode.targets.clone();
            if let Some(first) = mode_specs.first_mut() {
                first.separate_word = true;
            }
            // Rule 601.2c: its targets' references to its earlier targets
            // follow them to where they are in the whole list.
            for spec in &mut mode_specs {
                spec.shift_target_indices(specs.len());
            }
            specs.extend(mode_specs);
        }
        Ok(specs)
    }

    /// Rules 107.3a / 601.2b: casting it announces a value for X: its mana
    /// cost or an additional cost has an X.
    pub fn chooses_x(&self) -> bool {
        self.mana_cost.as_ref().is_some_and(|c| c.x_count() > 0)
            || self.additional_cost_has_x()
            || self.kicker_has_x()
            // Rule 702.148a: an X in the cleave cost.
            || self.cleave().is_some_and(|(c, _)| c.x_count() > 0)
            // Rule 702.173a: an X in the freerunning cost.
            || self.abilities.iter().any(|a| {
                matches!(a, Ability::Freerunning { cost, .. } if cost.x_count() > 0)
            })
            // Rule 702.34a: the rest of a flashback cost naming X.
            || self.abilities.iter().any(|a| {
                matches!(a, Ability::FlashbackAdditionalCost(c) if c.has_x())
            })
            // Rule 702.35a: the rest of a madness cost naming X.
            || self.abilities.iter().any(|a| {
                matches!(a, Ability::MadnessAdditionalCost(c) if c.has_x())
            })
    }

    /// Rules 702.33a / 107.3a: a kicker cost with an X ("Kicker {X}"): X
    /// is announced when it's paid (and is 0 when it isn't).
    pub fn kicker_has_x(&self) -> bool {
        use crate::ability::Cost;
        self.abilities.iter().any(|a| match a {
            Ability::Kicker(m) | Ability::Multikicker(m) => m.x_count() > 0,
            Ability::KickerCost(costs) => costs
                .iter()
                .any(|c| matches!(c, Cost::Mana(m) if m.x_count() > 0)),
            _ => false,
        })
    }

    /// Rules 107.3a / 601.2b: an additional cost printed on it has an X,
    /// announced as the spell is cast: "pay X life", "discard X cards"
    /// (701.9a), "blight X" (701.68a),
    /// "sacrifice X creatures" (701.21a), "waterbend {X}" (701.67a), or a
    /// restriction naming X ("sacrifice an
    /// artifact or creature with mana value X").
    pub fn additional_cost_has_x(&self) -> bool {
        self.abilities.iter().any(|a| match a {
            Ability::AdditionalCost(c) => c.has_x(),
            _ => false,
        })
    }

    pub fn has_type(&self, t: CardType) -> bool {
        self.types.contains(&t)
    }

    pub fn is_creature(&self) -> bool {
        self.has_type(CardType::Creature)
    }

    pub fn is_land(&self) -> bool {
        self.has_type(CardType::Land)
    }

    pub fn is_legendary(&self) -> bool {
        self.supertypes.contains(&Supertype::Legendary)
    }

    /// The object's names: one, or a split card's two (rule 709.4a: "A //
    /// B" is the names A and B; a Room permanent has only its unlocked
    /// halves' names, 709.5). None for an object with no name (an unknown
    /// card, or an empty name). Those an effect adds without listing them
    /// aren't here (`all_nonlegendary_creature_names`): ask `has_name` or
    /// `shares_name_with`.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        let unknown = self.unknown;
        self.name
            .split(" // ")
            .filter(move |n| !unknown && !n.is_empty())
    }

    /// Rules 201.2a / 709.4a: whether the object has this name (one of
    /// its names; a split card's "A // B" is had if one of A and B is). An
    /// object with no name has no name to match.
    pub fn has_name(&self, name: &str) -> bool {
        name.split(" // ").any(|wanted| {
            self.names().any(|n| n == wanted)
                || (self.all_nonlegendary_creature_names
                    && crate::registry::is_nonlegendary_creature_name(wanted))
        })
    }

    /// Rules 201.4, 712.16, 710.5, 201.4f: this and its faces and parts that
    /// have names of their own.
    pub(crate) fn named_faces(&self) -> impl Iterator<Item = &CardDefinition> {
        std::iter::once(self)
            .chain(self.back_face_definition())
            .chain(self.bottom_half())
            .chain(self.inset_spell.as_deref())
            .chain(self.prepare_spell.as_deref())
    }

    /// Whether the object has a name at all (rule 201.2b).
    pub fn is_named(&self) -> bool {
        self.all_nonlegendary_creature_names || self.names().next().is_some()
    }

    /// Rule 201.2a: two objects have the same name if they have a name in
    /// common; an object with no name doesn't share one with anything,
    /// not even another nameless object.
    pub fn shares_name_with(&self, other: &CardDefinition) -> bool {
        (self.all_nonlegendary_creature_names && other.all_nonlegendary_creature_names)
            || other.names().any(|n| self.has_name(n))
            || (other.all_nonlegendary_creature_names && self.names().any(|n| other.has_name(n)))
    }

    /// Rule 110.4: does the card become a permanent when it resolves?
    pub fn is_permanent_card(&self) -> bool {
        self.types.iter().any(|t| t.is_permanent_type())
    }

    /// The printed keyword abilities (ignores continuous effects).
    /// Whether it has this subtype: listed, or a creature type while it's
    /// every creature type (rules 205.3m, 702.73a).
    pub fn has_subtype(&self, subtype: &str) -> bool {
        self.subtypes.iter().any(|t| t == subtype)
            || (self.all_creature_types && crate::subtypes::creature_type_named(subtype).is_some())
    }

    /// Rule 702.73a: changeling, a characteristic-defining ability, makes
    /// the card every creature type, in every zone; 205.3d / 308.2: only a
    /// creature or kindred card has creature types.
    pub fn is_changeling(&self) -> bool {
        self.has_printed_keyword(Keyword::Changeling)
            && (self.has_type(CardType::Creature) || self.has_type(CardType::Kindred))
    }

    pub fn has_printed_keyword(&self, keyword: Keyword) -> bool {
        self.abilities
            .iter()
            .any(|a| matches!(a, Ability::Keyword(k) if *k == keyword))
    }

    /// Whether what looks for `keyword` finds this: it has that keyword or,
    /// for hexproof, a "hexproof from [quality]" ability, which is a hexproof
    /// ability (rules 702.11d-e).
    pub fn found_with_keyword(&self, keyword: Keyword) -> bool {
        self.has_printed_keyword(keyword)
            || (keyword == Keyword::Hexproof
                && self.abilities.iter().any(|a| {
                    matches!(a, Ability::HexproofFrom(_) | Ability::HexproofFromAbilities)
                }))
    }

    pub fn spell_ability(&self) -> Option<&SpellAbility> {
        self.abilities.iter().find_map(|a| match a {
            Ability::Spell(s) => Some(s),
            _ => None,
        })
    }

    /// An Aura that enchants a player: "Enchant player" (rule 702.5d).
    pub fn aura_enchanting_player(
        oracle_id: OracleId,
        name: &str,
        cost: &str,
        enchant: crate::target::ControllerFilter,
    ) -> Self {
        let mut c = Self::base(
            Some(oracle_id),
            name,
            Self::cost_or_none(cost),
            vec![CardType::Enchantment],
        );
        c.subtypes = vec!["Aura".to_string()];
        c.abilities.push(Ability::EnchantPlayer(enchant));
        c
    }

    /// The "Enchant player" of an Aura card that enchants players (rule
    /// 702.5d).
    pub fn enchant_player(&self) -> Option<crate::target::ControllerFilter> {
        self.abilities.iter().find_map(|a| match a {
            Ability::EnchantPlayer(f) => Some(*f),
            _ => None,
        })
    }

    /// The "Enchant [filter]" of an Aura card (rule 702.5a).
    pub fn enchant_filter(&self) -> Option<&ObjectFilter> {
        self.abilities.iter().find_map(|a| match a {
            Ability::Enchant(f) => Some(f),
            _ => None,
        })
    }

    /// Whether the card is an Equipment (rule 301.5: the Equipment subtype;
    /// or it has an equip ability, rule 702.6a).
    pub fn is_equipment(&self) -> bool {
        self.subtypes.iter().any(|s| s == "Equipment")
            || self.abilities.iter().any(crate::mechanics::equip::is_equip)
    }

    /// Rule 601.2c: what casting this card targets: an Aura's enchant
    /// ability (303.4a, 702.5a, 115.1b: an Aura spell always targets), else the spell's targets, or for a modal
    /// spell (601.2b / 700.2a) those of the chosen `mode` (700.2f: each
    /// mode has its own targeting requirements).
    pub fn cast_target_specs(&self, mode: Option<usize>) -> Result<Vec<TargetSpec>, InvalidAction> {
        if let Some(filter) = self.enchant_filter() {
            return Ok(vec![TargetSpec::object(filter.clone())]);
        }
        // Rule 702.5d: an Aura that enchants players targets a player.
        if let Some(filter) = self.enchant_player() {
            return Ok(vec![TargetSpec {
                filter: crate::target::TargetFilter::Player(filter),
                ..TargetSpec::any_target()
            }]);
        }
        let Some(spell) = self.spell_ability() else {
            return Ok(vec![]);
        };
        let bad = |reason: crate::i18n::Message| InvalidAction::InvalidChoice { reason };
        // Rules 700.2i / 107.1c: a spell choosing modes by pawprints may
        // choose none ("up to"); any it chooses are `modes`.
        if spell.pawprint_budget.is_some() {
            return match mode {
                None => Ok(vec![]),
                Some(_) => Err(bad(crate::i18n::msg!("errors-choose-modes-with-modes"))),
            };
        }
        // Rule 107.3a: "choose X" chooses none for 0.
        if spell.choose_x {
            return match mode {
                None => Ok(vec![]),
                Some(_) => Err(bad(crate::i18n::msg!("errors-choose-modes-with-modes"))),
            };
        }
        if spell.choose > 1 {
            return Err(bad(crate::i18n::msg!("errors-choose-several-modes")));
        }
        match (mode, spell.modes.is_empty()) {
            (None, true) => Ok(spell.targets.clone()),
            (Some(m), false) => spell
                .modes
                .get(m)
                .map(|m| m.targets.clone())
                .ok_or_else(|| bad(crate::i18n::msg!("errors-no-such-mode"))),
            (None, false) => Err(bad(crate::i18n::msg!("errors-choose-a-mode"))),
            (Some(_), true) => Err(bad(crate::i18n::msg!("errors-not-modal"))),
        }
    }

    /// Rule 601.2c: the targets announced for this spell given whether it
    /// was kicked: targets that depend on kicker are chosen only if it
    /// was (and those it replaces only if it wasn't).
    pub fn cast_target_specs_kicked(
        &self,
        mode: Option<usize>,
        kicked: bool,
    ) -> Result<Vec<TargetSpec>, InvalidAction> {
        Ok(self
            .cast_target_specs(mode)?
            .into_iter()
            .filter(|spec| spec.kicked.is_none_or(|k| k == kicked))
            .collect())
    }

    pub fn mana_value(&self) -> u32 {
        // Rules 713.5c / 202.3c: a melded permanent's is its front faces'.
        if let Some(Meld::Melded { mana_value }) = self.meld.as_deref() {
            return *mana_value;
        }
        // Rules 712.6d / 202.3a-b: the back face of a transforming
        // double-faced card has the mana value of its front face's mana
        // cost (a copy of it isn't double-faced, so its mana value is 0,
        // like any object without a mana cost). A double-faced token with
        // its back face up is a copy of one (707.8a): 202.3b / 712.6d, the
        // mana value of a copy of the back face is 0 even if the copy is
        // itself double-faced.
        if let Some(dfc) = &self.double_faced
            && dfc.back
            && dfc.kind == DoubleFacedKind::Transforming
            && !self.is_token
        {
            return dfc.other_face.mana_value();
        }
        self.mana_cost
            .as_ref()
            .map(ManaCost::mana_value)
            .unwrap_or(0)
    }
}
