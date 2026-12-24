use crate::helpers::*;
use crate::ids::BREAKNECK_RIDER_NECK_BREAKER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Breakneck Rider: At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
// // Neck Breaker: Attacking creatures you control get +1/+0 and have trample.
// At the beginning of each upkeep, if a player cast two or more spells last turn, transform this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BREAKNECK_RIDER_NECK_BREAKER,
        "Breakneck Rider",
        "{1}{R}{R}",
        &["Human", "Scout", "Werewolf"],
        3,
        3,
    )
    .with_ability(werewolf_transform_front())
    .with_back_face(
        CardDefinition::creature(
            BREAKNECK_RIDER_NECK_BREAKER,
            "Neck Breaker",
            "",
            &["Werewolf"],
            4,
            3,
        )
        .with_color_indicator(&[Color::Red])
        .with_ability(Ability::anthem(creatures_you_control().attacking(), 1, 0))
        .with_ability(Ability::grant(
            creatures_you_control().attacking(),
            Keyword::Trample,
        ))
        .with_ability(werewolf_transform_back()),
    )
}
