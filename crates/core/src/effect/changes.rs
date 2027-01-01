//! What a continuous effect changes, and how long it lasts (rules 611, 612, 613).

use super::{Amount, Objects, PlayerRef};
use crate::target::ObjectFilter;
use serde::{Deserialize, Serialize};

/// How long the continuous effects of an `Effect::ForAsLongAs` last: a
/// "for as long as" duration (rule 611.2b), or another stated duration
/// (611.2a) tied to a player's untap step, upkeep or turn.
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
pub enum ForAsLongAs {
    /// "For as long as [this permanent] remains on the battlefield": until
    /// it leaves (rule 400.7: it's a new object afterwards).
    SourceRemainsOnBattlefield,
    /// "For as long as you control [this permanent]": until it leaves the
    /// battlefield or another player gains control of it.
    YouControlSource,
    /// "For as long as [that player] is the monarch" (rules 611.2b, 726.1):
    /// the player fixed as this resolves; over once they aren't, even if they
    /// become the monarch again.
    IsMonarch(PlayerRef),
    /// "For as long as [object] is [filter]" (rule 611.2b): "for as long as
    /// this artifact remains tapped", "for as long as you control this
    /// creature and this creature remains tapped", "for as long as that
    /// creature is enchanted". The first object `what` denotes as this
    /// resolves, judged now each time (never by last known information:
    /// once it leaves its zone it's a new object, 400.7, and the duration
    /// is over); the filter's references ("you", targets) are fixed as it
    /// resolves.
    Matches {
        what: Objects,
        filter: crate::target::ObjectFilter,
    },
    /// "Until end of turn, for as long as [object] is [filter]" (rules
    /// 611.2a-b): as `Matches`, and no longer than the turn.
    MatchesThisTurn {
        what: Objects,
        filter: crate::target::ObjectFilter,
    },
    /// "[It] doesn't untap during [its controller's / your / that player's]
    /// next untap step" (rules 502.3, 611.2a): through the next untap step
    /// of the player (fixed as this resolves); `None` is "its controller's":
    /// each affected object stays affected through the next untap step of
    /// whoever controls it then.
    ThroughNextUntapStep(Option<PlayerRef>),
    /// "[It] doesn't untap during [its controller's / your] next `steps`
    /// untap steps" (rules 502.3, 611.2a): `ThroughNextUntapStep` for that
    /// many of them.
    ThroughNextUntapSteps {
        whose: Option<PlayerRef>,
        steps: u32,
    },
    /// "Until [its controller's / your] next untap step" (rule 611.2a): until
    /// that player's next untap step begins (a skipped one doesn't count,
    /// 614.10a); `None` as for `ThroughNextUntapStep`.
    UntilNextUntapStep(Option<PlayerRef>),
    /// "Until your next upkeep" (rule 611.2a): until the controller's next
    /// upkeep step begins.
    UntilYourNextUpkeep,
    /// "Until the end of your next upkeep" (rule 611.2a): through the first
    /// upkeep step of the controller to begin after this resolves.
    UntilTheEndOfYourNextUpkeep,
    /// "Until the end of [player]'s next turn" (rules 611.2a, 514.2): through
    /// the first turn of that player (fixed as this resolves) to begin after
    /// this one.
    UntilTheEndOfNextTurnOf(PlayerRef),
    /// "This turn and next turn" (rule 611.2a): until the end of the next
    /// turn, whoever's it is.
    ThisTurnAndNextTurn,
    /// "Until a player casts [a creature spell]" (rule 611.2a).
    UntilAPlayerCasts(crate::target::ObjectFilter),
    /// "During [player]'s next turn" (rule 611.2a): the effect applies only
    /// during that player's next turn (not during this one), to its very
    /// end (724.1). Restrictions (`Effect::restrict`, "can't attack during
    /// its controller's next turn") and control of the player
    /// (`Effect::control_player`) use it.
    DuringNextTurn(PlayerRef),
    /// "During [player]'s next combat phase" (rules 611.2a, 500.8): the
    /// effect applies only once that player's next combat phase begins (a
    /// combat phase already under way doesn't count) and ends with it
    /// (511.2): restrictions ("attacks during its controller's next combat
    /// phase if able", 508.1d) and control of the player.
    DuringNextCombatPhase(PlayerRef),
    /// "[Each of those creatures attacks] that combat [if able]" after
    /// "there is an additional combat phase" (rules 611.2a, 500.8): the
    /// effect applies only during the combat phase added last (its own
    /// resolution's, as `DelayedAt::BeginningOfAddedCombat`), and ends with
    /// it (511.2), or with the turn if that phase never happens.
    DuringAddedCombatPhase,
    /// "Until [this] finishes resolving" (rule 611.2a).
    ThisResolution,
    /// "While that spell is resolving" (rule 611.2a), of the first object
    /// this denotes, a spell on the stack; never, if it leaves the stack
    /// some other way.
    WhileItResolves(Objects),
    /// "Until the next end step" (rules 611.2a, 513.1): until the next end
    /// step begins, whoever's turn it is in ("Shards you control become
    /// copies of it until the next end step").
    UntilTheNextEndStep,
    /// "For the rest of the game" (rule 611.2a: a stated duration that
    /// lasts until the game ends): "they can't gain life for the rest of the
    /// game" (`Effect::player_gets`).
    TheRestOfTheGame,
}

/// The kind of word a text-changing effect may replace (rule 612.2).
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
pub enum TextWordKind {
    /// Color words ("black" in "target black spell").
    Color,
    /// Basic land types ("swampwalk").
    BasicLandType,
}

/// A word a text-changing effect replaces (rule 612.2): a color word or a
/// basic land type.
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
pub enum TextWord {
    Color(crate::mana::Color),
    BasicLandType(String),
    /// A creature type (rule 205.3m), also where it names a token (612.2a).
    CreatureType(String),
}

impl TextWord {
    /// Every replacement of one color word with another, or one basic
    /// land type with another ("replace all instances of one color word
    /// with another or one basic land type with another").
    pub fn all_replacements() -> Vec<(TextWord, TextWord)> {
        let mut out = vec![];
        for f in crate::mana::Color::ALL {
            for t in crate::mana::Color::ALL {
                if f != t {
                    out.push((TextWord::Color(f), TextWord::Color(t)));
                }
            }
        }
        let lands = ["Plains", "Island", "Swamp", "Mountain", "Forest"];
        for f in lands {
            for t in lands {
                if f != t {
                    out.push((
                        TextWord::BasicLandType(f.into()),
                        TextWord::BasicLandType(t.into()),
                    ));
                }
            }
        }
        out
    }

    /// Rule 612.2: the replacements of one kind of word only.
    pub fn replacements_of(kind: TextWordKind) -> Vec<(TextWord, TextWord)> {
        TextWord::all_replacements()
            .into_iter()
            .filter(|(from, _)| match kind {
                TextWordKind::Color => matches!(from, TextWord::Color(_)),
                TextWordKind::BasicLandType => matches!(from, TextWord::BasicLandType(_)),
            })
            .collect()
    }
}

/// Which abilities of other objects an effect copies as it begins
/// (`CharacteristicChanges::add_abilities_of`; rules 611.2c, 613.1f): each
/// instance of `keywords`, with `landwalk` every landwalk ability
/// (702.14c), and with `protection` every protection ability (702.16a)
/// that an object matching `from` has.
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
pub struct AbilitiesOf {
    pub from: ObjectFilter,
    pub keywords: Vec<crate::ability::Keyword>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub landwalk: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub protection: bool,
}

/// Changes to an object's characteristics made by a continuous effect,
/// applied in layer order (rule 613.1): types (layer 4), color (layer 5),
/// abilities (layer 6), base power/toughness (layer 7b).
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
pub struct CharacteristicChanges {
    /// "Is a [type] ... and loses all other card types" (613.1d).
    pub set_types: Option<Vec<crate::card::CardType>>,
    /// "Is a [type] in addition to its other types".
    pub add_types: Vec<crate::card::CardType>,
    /// "Isn't a [type]" (rule 613.1d): it loses these card types, keeping
    /// its other types (and, 205.1a, only the subtypes of those: impending's
    /// "it's not a creature", 702.176a). Applied after the types set or added in the
    /// same effect.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lose_types: Vec<crate::card::CardType>,
    /// "Is the chosen type in addition to its other types" (the source's
    /// as-enters creature-type choice; for a resolving effect, the type
    /// chosen as it resolved, fixed then, 611.2c: "becomes the basic land
    /// type of your choice in addition to its other types", 305.7).
    pub add_chosen_type: bool,
    pub set_subtypes: Option<Vec<String>>,
    pub add_subtypes: Vec<String>,
    /// "Has the creature types of [those]" in addition to its own (rules
    /// 205.3m, 613.1d), read as the layers apply, with the source of the
    /// static ability as "this". Only for a static ability.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub add_creature_types_of: Option<Box<crate::target::ObjectFilter>>,
    /// "Is no longer a [subtype]" / "that's no longer an Equipment" (rules
    /// 205.1a, 613.1d): it loses these subtypes, whatever kind they are.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lose_subtypes: Vec<String>,
    /// "Is all creature types" / "gains all creature types" (rules 205.3m,
    /// 613.1d): it's every creature type in addition to its other types.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub all_creature_types: bool,
    /// "Loses all creature types" (rules 205.3m, 613.1d): it has no creature
    /// type, changeling's included (applied after it, 613.3).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub lose_all_creature_types: bool,
    /// "Becomes a [type]", losing all its subtypes, before `set_subtypes`
    /// (rule 205.1a): they don't come back if it's given a card type again.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub lose_all_subtypes: bool,
    /// "Loses all land types" (rule 613.1d): it has no land type (its other
    /// subtypes stay, 205.1a).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub lose_all_land_types: bool,
    /// "Is the chosen type" (rules 305.7, 205.1a): its land types are set to
    /// the basic land type chosen for the source (as it entered, 614.12a,
    /// or, for a resolving effect, as it resolved, 608.2d: fixed then,
    /// 611.2c), so it loses its old land types and its rules-text
    /// abilities and has the new type's mana ability. A creature type
    /// chosen replaces its creature types instead (205.1a). None chosen: no
    /// change.
    #[serde(
        default,
        alias = "set_chosen_land_type",
        skip_serializing_if = "std::ops::Not::not"
    )]
    pub set_chosen_type: bool,
    /// The same with the second type chosen ("basic lands of the first
    /// chosen type are the second chosen type").
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub set_second_chosen_type: bool,
    /// "Is [legendary] in addition to its other types" (rules 205.4b,
    /// 613.1d: a supertype is gained without changing its card types or
    /// subtypes, and it keeps its other supertypes).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub add_supertypes: Vec<crate::card::Supertype>,
    /// "Isn't [snow]" / "isn't legendary" (rules 205.4, 613.1d: a
    /// supertype is lost without changing its card types, subtypes or
    /// other supertypes). Applied after `add_supertypes` of the same
    /// effect.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lose_supertypes: Vec<crate::card::Supertype>,
    /// "Is [colors]" / "is colorless" (rules 105.3, 613.1e).
    pub set_colors: Option<Vec<crate::mana::Color>>,
    /// "Is [color] in addition to its other colors" (613.1e).
    #[serde(default)]
    pub add_colors: Vec<crate::mana::Color>,
    /// "Is the chosen color" / "becomes that color" (rules 105.3, 613.1e):
    /// the new color replaces the old ones. For a static ability, the
    /// source's chosen color (607.2d; none chosen, no change); for an
    /// effect of a resolving spell or ability, fixed as it's created (rule
    /// 611.2c): the color of the mana it added, if it added colored mana
    /// ("add one mana of any color; this becomes that color"), otherwise
    /// the source's chosen color (`Effect::ChooseColor`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub set_chosen_color: bool,
    /// "Is the chosen color in addition to its other colors" (rules 105.3,
    /// 613.1e): as `set_chosen_color`, but the chosen color is added to the
    /// object's colors instead of replacing them.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub add_chosen_color: bool,
    /// "Loses all abilities" (613.1f; 113.10b: every instance of each).
    pub lose_all_abilities: bool,
    /// With `lose_all_abilities`: "loses all abilities except mana
    /// abilities" (rules 613.1f, 605.1a): its mana abilities stay.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub keep_mana_abilities: bool,
    /// "Gains [ability]" (rule 113.10).
    pub add_abilities: Vec<crate::ability::Ability>,
    /// "Gain [keyword] until end of turn if [a matching object] has
    /// [it]": the abilities the matching objects have as the resolving
    /// effect begins (rules 611.2c, 613.1f), added to `add_abilities` then.
    /// Only for an effect a spell or ability creates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub add_abilities_of: Option<AbilitiesOf>,
    /// "Loses [keyword]" (rules 613.1f, 113.10b: every instance of it).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lose_keywords: Vec<crate::ability::Keyword>,
    /// "Loses this ability" (rule 113.10b): the activated ability whose
    /// resolution creates the effect, added to `lose_abilities` then.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub lose_this_ability: bool,
    /// "Loses all landwalk abilities", "loses flanking": every ability of
    /// these keywords (rules 613.1f, 113.10b, 702.1), for keywords that
    /// aren't a `Keyword`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lose_keyword_abilities: Vec<crate::ability::KeywordAbility>,
    /// "Gains landwalk of each of [those lands'] land types" (rules
    /// 702.14a, 205.3i): a landwalk ability for each land type they have,
    /// or last had (608.2h), added to `add_abilities` as the effect begins
    /// (611.2c). Only for an effect a spell or ability creates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub add_landwalk_of: Option<Box<Objects>>,
    /// "Loses '[ability]'" (rules 613.1f, 113.10b: every instance of it, an
    /// instance another effect gave it included). An ability gained later
    /// than the effect stays (613.7).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lose_abilities: Vec<crate::ability::Ability>,
    /// "Loses protection from [color]" (rules 613.1f, 113.10b, 702.16h):
    /// every protection from one of these colors, by itself or as one of
    /// the colors of "protection from each color"; its protections from
    /// other colors and other qualities stay.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lose_protection_from: Vec<crate::mana::Color>,
    /// "With base power and toughness N/N" (613.4b).
    pub set_base_pt: Option<(i32, i32)>,
    /// Sets only the base power, or only the base toughness (613.4b; an
    /// exchanged value, 701.12g).
    #[serde(default)]
    pub set_base_power: Option<i32>,
    #[serde(default)]
    pub set_base_toughness: Option<i32>,
    /// "With power and toughness each equal to the number of [kind]
    /// counters on it" (613.4b), for each affected object.
    #[serde(default)]
    pub base_pt_from_counters: Option<crate::object::CounterKind>,
    /// "With base power and base toughness each equal to its mana value"
    /// (rule 613.4b): amounts computed for each affected object
    /// (`Objects::Affected`): all along for a static ability's effect
    /// (611.3a), once as it's created for a resolving one's (611.2d).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub set_base_pt_amounts: Option<(Amount, Amount)>,
    /// "Named [name]": the name is set alongside the type changes (rule
    /// 612.8: it has only that name).
    pub set_name: Option<String>,
    /// "Its name is the chosen name" (rule 612.8): the last name chosen for
    /// the source of the static ability (607.2d), or as a resolving effect
    /// creates this, fixed then (611.2c). None chosen: no change.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub set_chosen_name: bool,
    /// "Has all names of nonlegendary creature cards in addition to its
    /// name" (rule 201.2a), applied with the type changes, as `set_name` is;
    /// after the name set in the same effect.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub all_nonlegendary_creature_names: bool,
}

impl CharacteristicChanges {
    /// Whether it sets subtypes to a chosen type, the first or the second.
    pub(crate) fn sets_chosen_type(&self) -> bool {
        self.set_chosen_type || self.set_second_chosen_type
    }
}
