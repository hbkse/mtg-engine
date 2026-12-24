use crate::ids::SKYBOX_FERRY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Skybox Ferry: Flying
// Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SKYBOX_FERRY, "Skybox Ferry", "{5}")
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::crew(2))
        .with_ability(Ability::cycling("{2}"))
}
