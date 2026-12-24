use crate::helpers::*;
use crate::ids::DECANTER_OF_ENDLESS_WATER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Decanter of Endless Water: You have no maximum hand size.
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        DECANTER_OF_ENDLESS_WATER,
        "Decanter of Endless Water",
        "{3}",
    )
    .with_ability(Ability::Static(StaticAbility::NoMaximumHandSize))
    .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
}
