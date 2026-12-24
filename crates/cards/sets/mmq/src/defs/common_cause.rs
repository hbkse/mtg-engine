use crate::helpers::*;
use crate::ids::COMMON_CAUSE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Common Cause: Nonartifact creatures get +2/+2 as long as they all share a color.
pub fn card() -> CardDefinition {
    let creatures = || ObjectFilter::creature().not_type(CardType::Artifact);
    CardDefinition::enchantment(COMMON_CAUSE, "Common Cause", "{2}{W}").with_ability(
        Ability::as_long_as(
            // As many share one color as there are (ruling).
            Condition::AmountAtLeast {
                amount: Amount::Minus(
                    Box::new(Amount::Aggregate {
                        over: Objects::Matching(creatures()),
                        what: Aggregate::GreatestNumberSharingAColor,
                    }),
                    Box::new(count(creatures())),
                ),
                n: 0,
            },
            StaticAbility::ModifyPowerToughness {
                filter: creatures(),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
            },
        ),
    )
}
