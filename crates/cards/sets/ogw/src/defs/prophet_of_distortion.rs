use crate::helpers::*;
use crate::ids::PROPHET_OF_DISTORTION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Prophet of Distortion: Devoid (This card has no color.)
// {3}{C}: Draw a card. ({C} represents colorless mana.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROPHET_OF_DISTORTION,
        "Prophet of Distortion",
        "{U}",
        &["Eldrazi", "Drone"],
        1,
        2,
    )
    .devoid()
    .with_ability(
        Ability::activated(vec![mana("{3}{C}")], vec![], Effect::draw(1))
            .with_text("{3}{C}: Draw a card. ({C} represents colorless mana.)"),
    )
}
