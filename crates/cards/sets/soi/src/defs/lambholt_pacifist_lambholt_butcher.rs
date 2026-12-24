use crate::helpers::*;
use crate::ids::LAMBHOLT_PACIFIST_LAMBHOLT_BUTCHER;
use mtg_engine_core::ability::{Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Lambholt Pacifist: This creature can't attack unless you control a creature with power 4 or greater.
// At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
// // Lambholt Butcher: At the beginning of each upkeep, if a player cast two or more spells last turn, transform this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LAMBHOLT_PACIFIST_LAMBHOLT_BUTCHER,
        "Lambholt Pacifist",
        "{1}{G}",
        &["Human", "Shaman", "Werewolf"],
        3,
        3,
    )
    // Rule 508.1c: a restriction while the condition doesn't hold.
    .with_ability(self_static(
        Condition::Not(Box::new(you_control_one(
            ObjectFilter::creature().min_power(4),
        ))),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantAttack,
        },
    ))
    .with_ability(werewolf_transform_front())
    .with_back_face(
        CardDefinition::creature(
            LAMBHOLT_PACIFIST_LAMBHOLT_BUTCHER,
            "Lambholt Butcher",
            "",
            &["Werewolf"],
            4,
            4,
        )
        .with_color_indicator(&[Color::Green])
        .with_ability(werewolf_transform_back()),
    )
}
