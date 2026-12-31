use crate::helpers::*;
use crate::ids::THUNDERING_SPINEBACK;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Thundering Spineback: Other Dinosaurs you control get +1/+1.
// {5}{G}: Create a 3/3 green Dinosaur creature token with trample. (It can deal excess combat damage to the player or planeswalker it's attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THUNDERING_SPINEBACK,
        "Thundering Spineback",
        "{5}{G}{G}",
        &["Dinosaur"],
        5,
        5,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .subtype("Dinosaur")
            .you_control()
            .other(),
        1,
        1,
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{5}{G}")],
            vec![],
            Effect::create_tokens(token("xln", token_ids::DINOSAUR_3_3_GREEN_TRAMPLE), 1),
        )
        .with_text("{5}{G}: Create a 3/3 green Dinosaur creature token with trample."),
    )
}
