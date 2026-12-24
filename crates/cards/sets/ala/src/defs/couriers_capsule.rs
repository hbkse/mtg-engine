use crate::helpers::*;
use crate::ids::COURIERS_CAPSULE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Courier's Capsule: {1}{U}, {T}, Sacrifice this artifact: Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(COURIERS_CAPSULE, "Courier's Capsule", "{1}{U}").with_ability(
        Ability::activated(
            vec![mana("{1}{U}"), Cost::Tap, Cost::SacrificeThis],
            vec![],
            Effect::draw(2),
        )
        .with_text("{1}{U}, {T}, Sacrifice this artifact: Draw two cards."),
    )
}
