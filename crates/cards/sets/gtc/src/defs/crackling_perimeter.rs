use crate::helpers::*;
use crate::ids::CRACKLING_PERIMETER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Crackling Perimeter: Tap an untapped Gate you control: This enchantment deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CRACKLING_PERIMETER, "Crackling Perimeter", "{1}{R}").with_ability(
        Ability::activated(
            vec![Cost::tap_matching(
                ObjectFilter::permanent()
                    .subtype("Gate")
                    .you_control()
                    .tapped(false),
                1,
            )],
            vec![],
            damage_each_opponent(1),
        )
        .with_text(
            "Tap an untapped Gate you control: This enchantment deals 1 damage to each opponent.",
        ),
    )
}
