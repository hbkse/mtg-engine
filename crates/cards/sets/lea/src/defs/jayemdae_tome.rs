use crate::helpers::*;
use crate::ids::JAYEMDAE_TOME;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Jayemdae Tome: {4}, {T}: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(JAYEMDAE_TOME, "Jayemdae Tome", "{4}")
        .with_subtypes(&["Book"])
        .with_ability(
            Ability::activated(vec![mana("{4}"), Cost::Tap], vec![], Effect::draw(1))
                .with_text("{4}, {T}: Draw a card."),
        )
}
