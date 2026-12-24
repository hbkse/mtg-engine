use crate::ids::DEVIL_DINOSAUR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Devil Dinosaur: Trample
// Other Dinosaurs you control get +1/+1 and have hexproof. (They can't be the targets of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    let others = || {
        ObjectFilter::permanent()
            .subtype("Dinosaur")
            .you_control()
            .other()
    };
    CardDefinition::creature(
        DEVIL_DINOSAUR,
        "Devil Dinosaur",
        "{2}{G}{G}",
        &["Dinosaur"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::anthem(others(), 1, 1))
    .with_ability(Ability::grant(others(), Keyword::Hexproof))
}
