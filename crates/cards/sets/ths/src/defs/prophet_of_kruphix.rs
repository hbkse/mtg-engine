use crate::ids::PROPHET_OF_KRUPHIX;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Prophet of Kruphix: Untap all creatures and lands you control during each other player's untap step.
// You may cast creature spells as though they had flash.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROPHET_OF_KRUPHIX,
        "Prophet of Kruphix",
        "{3}{G}{U}",
        &["Human", "Wizard"],
        2,
        3,
    )
    .with_ability(Ability::Static(
        StaticAbility::UntapDuringOtherPlayersUntapSteps {
            filter: ObjectFilter::permanent()
                .any_type(&[CardType::Creature, CardType::Land])
                .you_control(),
        },
    ))
    .with_ability(Ability::Static(StaticAbility::CastAsThoughFlash {
        spells: ObjectFilter::spell().with_type(CardType::Creature),
    }))
}
