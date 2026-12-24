use crate::helpers::*;
use crate::ids::CALLER_OF_THE_HUNT;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Caller of the Hunt: As an additional cost to cast this spell, choose a creature type.
// Caller of the Hunt's power and toughness are each equal to the number of creatures of the chosen type on the battlefield.
pub fn card() -> CardDefinition {
    // Rule 607.2d: the type chosen as it was cast, remembered by the permanent;
    // none chosen, 0/0.
    let of_the_type = || count(ObjectFilter::creature().chosen_type());
    CardDefinition::creature(
        CALLER_OF_THE_HUNT,
        "Caller of the Hunt",
        "{2}{G}",
        &["Human"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_ability(Ability::AdditionalCost(Cost::ChooseCreatureType))
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: of_the_type(),
            toughness: of_the_type(),
        },
    ))
}
