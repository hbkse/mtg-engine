use crate::helpers::*;
use crate::ids::REGISAUR_ALPHA;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Regisaur Alpha: Other Dinosaurs you control have haste.
// When this creature enters, create a 3/3 green Dinosaur creature token with trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REGISAUR_ALPHA,
        "Regisaur Alpha",
        "{3}{R}{G}",
        &["Dinosaur"],
        4,
        4,
    )
    .with_ability(Ability::grant(
        ObjectFilter::permanent()
            .subtype("Dinosaur")
            .you_control()
            .other(),
        Keyword::Haste,
    ))
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("xln", token_ids::DINOSAUR_3_3_GREEN_TRAMPLE),
            1,
        ))
        .with_text(
            "When this creature enters, create a 3/3 green Dinosaur creature token with trample.",
        ),
    )
}
