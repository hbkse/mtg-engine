//! The mana an effect makes (rule 106).

use super::{Amount, Objects, amount_or_number, objects_or_filter};
use crate::mana::ManaType;
use crate::target::ObjectFilter;
use serde::{Deserialize, Serialize};

/// What a mana ability produces (rule 106.1).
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
pub enum ManaProduce {
    /// "Add {R}{R}{R}{G}{G}{G}".
    Fixed(Vec<ManaType>),
    /// "Add one mana of any color" / "Add {B} or {R}": the activating
    /// player picks (`ManaSource::mana_choice`), `count` of that type.
    Choice { options: Vec<ManaType>, count: u32 },
    /// "Add one mana of the chosen color" (the source's as-enters choice,
    /// rule 607.2d, or the color an earlier `Effect::ChooseColor` of the
    /// same ability chose: "Choose a color. Target player adds three mana
    /// of the chosen color for each ..."), `count` of it (608.2h: computed
    /// as it resolves). Rule 605.2: with no color chosen it adds nothing,
    /// but it's still a mana ability; 607.5a: an undefined choice does
    /// nothing. (A plain number, as states saved before it was an `Amount`
    /// have it, still reads as `Fixed`.)
    ChosenColor {
        #[serde(deserialize_with = "amount_or_number")]
        count: Amount,
    },
    /// "Add {R} or one mana of the chosen color" (the source's as-enters
    /// choice, rule 607.2d): the activating player picks
    /// (`ManaSource::mana_choice`) among `options` and that color; with no
    /// color chosen (607.5a), among `options` alone.
    ChoiceOrChosenColor { options: Vec<ManaType> },
    /// "Add one mana of either of the circled colors" (rule 207.5; the
    /// source's `CardDefinition::circled_colors`): the activating player
    /// picks (`ManaSource::mana_choice`); with none circled (607.5a), it adds
    /// nothing.
    CircledColors,
    /// "Add one mana of this permanent's last noted type" (rule 607.2e):
    /// none if nothing was noted.
    NotedType,
    /// "Add this artifact's last noted type and amount of mana" (rule
    /// 607.2e): all the mana `Effect::NoteManaSpent` noted.
    NotedTypeAndAmount,
    /// "Add {G} for each charge counter on this enchantment" / "Choose a
    /// color. Add one mana of that color for each ...": `count` mana (rule
    /// 608.2h: computed as it resolves) of one type among `options`, the
    /// activating player's choice when there are several
    /// (`ManaSource::mana_choice`).
    ChoiceCounted {
        options: Vec<ManaType>,
        count: Amount,
    },
    /// "Add two mana of any one color and two mana of any other color"
    /// (rule 106.1a): for each count in turn, that much mana of one type
    /// among `options`, each type different from the ones chosen before;
    /// chosen as the effect resolves (608.2d), or for a mana ability named in
    /// the payment (`AdditionalCost::ManaCombination`), as it may be paying a
    /// cost.
    DifferentColors {
        options: Vec<ManaType>,
        counts: Vec<u32>,
    },
    /// "Add {G} for each Elf you control".
    Per {
        mana: ManaType,
        filter: ObjectFilter,
    },
    /// "Add one mana of any [color / type] that [a land an opponent
    /// controls] could produce" (rule 106.7): the activating player picks
    /// (`ManaSource::mana_choice`) among the types the permanents `of`
    /// denotes could produce: those matching a filter (`Matching`), or
    /// `PermanentsPaidForCost` ("the sacrificed land", as it last existed,
    /// 608.2h; "that land", untapped for the cost); if there are none, no
    /// mana (106.5).
    /// `count` of that type, computed as it resolves (default one: "add
    /// three mana of that type instead" is `Amount::IfElse`). Written with
    /// `ManaProduce::could_produce(..)` and `.with_count(..)`.
    CouldProduce {
        /// (Saved as `filter`, the filter alone, before it took `Objects`.)
        #[serde(alias = "filter", deserialize_with = "objects_or_filter")]
        of: Objects,
        colors_only: bool,
        #[serde(default = "Amount::one", skip_serializing_if = "Amount::is_one")]
        count: Amount,
    },
    /// "Add one mana of any type that land produced": in a triggered mana
    /// ability that triggers on a permanent being tapped for mana (rule
    /// 106.12a), one mana of a type the triggering ability produced.
    OneOfTypesProduced,
    /// "Add an additional one mana of any type that land produced for each
    /// ...": like `OneOfTypesProduced`, `count` mana, each of a type the
    /// triggering ability produced (Sasaya's Essence's ruling: "any
    /// combination of" them).
    AnyOfTypesProduced { count: Amount },
    /// "Add mana equal to [object]'s mana cost": the mana its symbols
    /// represent (see `Symbols`).
    ManaCostOf(Objects),
    /// "For each colored mana symbol in [object]'s mana cost, add one mana of
    /// that color" (rule 107.4): a monocolored hybrid symbol is one of its
    /// color, a Phyrexian one of its color; of a symbol that is two colors
    /// (107.4e), the player adding it chooses one.
    ColoredSymbolsOf(Objects),
    /// "Add N mana in any combination of colors" (rule 106.1a: the player
    /// adding it chooses the color of each; for a mana ability, as it's
    /// activated, 605.3b: `AdditionalCost::ManaCombination` in the payment;
    /// otherwise as it resolves, one at a time). `options` are the types
    /// each may be: the five colors, or those named ("any combination of
    /// {U} and/or {R}"). With `colors_of`, only the colors among the
    /// objects matching that filter ("in any combination of its colors",
    /// rules 105.1, 106.1a; none if they're colorless, 106.5), as the
    /// ability is activated or resolves.
    AnyCombination {
        count: Amount,
        #[serde(default = "five_colors")]
        options: Vec<ManaType>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        colors_of: Option<ObjectFilter>,
    },
    /// "For each color among [filter permanents], add one mana of that
    /// color" (rules 105.1, 106.1a): no choice; colorless isn't a color
    /// (105.2c).
    EachColorAmong(ObjectFilter),
    /// "Add one mana of any color in your commander's color identity"
    /// (rule 903.4f): that quality is undefined for a player without a
    /// commander, and that part of the ability does nothing. This engine
    /// plays no Commander games (903.3: no card is anyone's commander), so
    /// it adds no mana (the Command Tower and Arcane Signet rulings).
    CommanderColorIdentity,
    /// The mana these symbols represent: a colored or colorless symbol one
    /// mana of that type, a Phyrexian symbol one mana of its color (rule
    /// 106.9), a generic symbol that much colorless mana (106.10), X none;
    /// for a hybrid symbol the player adding it chooses one half (106.8).
    Symbols(Vec<crate::mana::ManaSymbol>),
}

/// Rule 106.1a: whether `mana` is what a `ManaProduce::DifferentColors` of
/// `options` and `counts` may add: each count of one type, no type twice.
pub(crate) fn is_of_different_colors(
    mana: &[ManaType],
    options: &[ManaType],
    counts: &[u32],
) -> bool {
    let mut chosen: std::collections::BTreeMap<ManaType, u32> = Default::default();
    for m in mana {
        *chosen.entry(*m).or_default() += 1;
    }
    let sorted = |mut counts: Vec<u32>| {
        counts.sort();
        counts
    };
    chosen.keys().all(|m| options.contains(m))
        && sorted(chosen.into_values().collect()) == sorted(counts.to_vec())
}

/// Rule 106.1a: every combination of mana a `ManaProduce::DifferentColors` of
/// `options` and `counts` may add.
pub(crate) fn different_colors(options: &[ManaType], counts: &[u32]) -> Vec<Vec<ManaType>> {
    let Some((first, rest)) = counts.split_first() else {
        return vec![vec![]];
    };
    let mut ways: Vec<Vec<ManaType>> = vec![];
    for m in options {
        let others: Vec<ManaType> = options.iter().copied().filter(|o| o != m).collect();
        for way in different_colors(&others, rest) {
            let mut mana = vec![*m; *first as usize];
            mana.extend(way);
            mana.sort();
            if !ways.contains(&mana) {
                ways.push(mana);
            }
        }
    }
    ways
}

/// Rule 106.1a: the five colors of mana (`ManaProduce::AnyCombination`'s
/// default choices).
fn five_colors() -> Vec<ManaType> {
    crate::mana::Color::ALL
        .iter()
        .map(|c| ManaType::from_color(*c))
        .collect()
}

impl ManaProduce {
    /// "Add one mana of any [color / type] that [filter] could produce"
    /// (rule 106.7).
    pub fn could_produce(filter: ObjectFilter, colors_only: bool) -> ManaProduce {
        ManaProduce::could_produce_of(Objects::Matching(filter), colors_only)
    }
    /// "Add one mana of any [color / type] that [these objects] could
    /// produce" (rule 106.7).
    pub fn could_produce_of(of: Objects, colors_only: bool) -> ManaProduce {
        ManaProduce::CouldProduce {
            of,
            colors_only,
            count: Amount::one(),
        }
    }
    /// That many mana of the chosen type instead of one (`CouldProduce`).
    pub fn with_count(self, count: Amount) -> ManaProduce {
        match self {
            ManaProduce::CouldProduce {
                of, colors_only, ..
            } => ManaProduce::CouldProduce {
                of,
                colors_only,
                count,
            },
            other => panic!("with_count on {other:?}"),
        }
    }
    /// "Add N mana in any combination of colors" (rule 106.1a).
    pub fn any_combination(count: Amount) -> ManaProduce {
        ManaProduce::AnyCombination {
            count,
            options: five_colors(),
            colors_of: None,
        }
    }

    /// "Add N mana in any combination of [these types]" ("{U} and/or
    /// {R}", rule 106.1a).
    pub fn any_combination_of(count: Amount, options: Vec<ManaType>) -> ManaProduce {
        ManaProduce::AnyCombination {
            count,
            options,
            colors_of: None,
        }
    }

    /// "Add N mana in any combination of its colors" (rules 105.1, 106.1a):
    /// the colors among the objects matching `of`.
    pub fn any_combination_of_colors_of(count: Amount, of: ObjectFilter) -> ManaProduce {
        ManaProduce::AnyCombination {
            count,
            options: five_colors(),
            colors_of: Some(of),
        }
    }
}
