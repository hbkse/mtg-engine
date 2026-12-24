use crate::helpers::*;
use crate::ids::MASTER_TRINKETEER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Master Trinketeer: Servos and Thopters you control get +1/+1.
// {3}{W}: Create a 1/1 colorless Servo artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MASTER_TRINKETEER,
        "Master Trinketeer",
        "{2}{W}",
        &["Dwarf", "Artificer"],
        3,
        2,
    )
    // Rule 109.2: the subtypes alone, any permanent with one of them.
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .you_control()
            .subtype("Servo")
            .subtype("Thopter"),
        1,
        1,
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{3}{W}")],
            vec![],
            Effect::create_tokens(token("kld", token_ids::SERVO), 1),
        )
        .with_text("{3}{W}: Create a 1/1 colorless Servo artifact creature token."),
    )
}
