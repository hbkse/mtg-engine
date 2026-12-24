use crate::helpers::*;
use crate::ids::NIGHTSTALKER_ENGINE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Nightstalker Engine: Nightstalker Engine's power is equal to the number of creature cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIGHTSTALKER_ENGINE,
        "Nightstalker Engine",
        "{4}{B}",
        &["Nightstalker"],
        0,
        3,
    )
    .star_pt(true, false)
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: count(creature_card_in_your_graveyard()),
            toughness: Amount::Fixed(3),
        },
    ))
}
