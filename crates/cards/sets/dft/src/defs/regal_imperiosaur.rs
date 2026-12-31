use crate::ids::REGAL_IMPERIOSAUR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Regal Imperiosaur: Other Dinosaurs you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REGAL_IMPERIOSAUR,
        "Regal Imperiosaur",
        "{1}{G}{G}",
        &["Dinosaur"],
        5,
        4,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .subtype("Dinosaur")
            .you_control()
            .other(),
        1,
        1,
    ))
}
