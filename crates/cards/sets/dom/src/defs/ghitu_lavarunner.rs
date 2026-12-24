use crate::helpers::*;
use crate::ids::GHITU_LAVARUNNER;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ghitu Lavarunner: As long as there are two or more instant and/or sorcery cards in your graveyard, this creature gets +1/+0 and has haste.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHITU_LAVARUNNER,
        "Ghitu Lavarunner",
        "{R}",
        &["Human", "Wizard"],
        1,
        2,
    )
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: Amount::Aggregate {
                over: Objects::Matching(instant_or_sorcery_in_graveyard()),
                what: Aggregate::Count,
            },
            n: 2,
        },
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: Amount::Aggregate {
                over: Objects::Matching(instant_or_sorcery_in_graveyard()),
                what: Aggregate::Count,
            },
            n: 2,
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Haste)),
        },
    ))
}
