use crate::helpers::*;
use crate::ids::COILING_WOODWORM;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Coiling Woodworm: Coiling Woodworm's power is equal to the number of Forests on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COILING_WOODWORM,
        "Coiling Woodworm",
        "{2}{G}",
        &["Insect", "Worm"],
        0,
        1,
    )
    .star_pt(true, false)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: count(ObjectFilter::permanent().subtype("Forest")),
            toughness: Amount::Fixed(1),
        },
    ))
}
