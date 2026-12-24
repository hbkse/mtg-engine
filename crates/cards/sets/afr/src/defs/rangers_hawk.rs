use crate::helpers::*;
use crate::ids::RANGERS_HAWK;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Ranger's Hawk: Flying
// {3}, {T}, Tap another untapped creature you control: Venture into the dungeon. Activate only as a sorcery. (Enter the first room or advance to the next room.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(RANGERS_HAWK, "Ranger's Hawk", "{W}", &["Bird"], 1, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![
                    mana("{3}"),
                    Cost::Tap,
                    Cost::tap_matching(creatures_you_control().other().tapped(false), 1),
                ],
                vec![],
                Effect::venture(),
            )
            .activate_only_as_sorcery()
            .with_text("{3}, {T}, Tap another untapped creature you control: Venture into the dungeon. Activate only as a sorcery."),
        )
}
