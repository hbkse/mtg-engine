use crate::helpers::*;
use crate::ids::SALT_ROAD_PACKBEAST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Salt Road Packbeast: Affinity for creatures
// When this creature enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SALT_ROAD_PACKBEAST,
        "Salt Road Packbeast",
        "{5}{W}",
        &["Beast"],
        4,
        3,
    )
    .with_ability(Ability::Affinity(creatures_you_control()))
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this creature enters, draw a card."),
    )
}
