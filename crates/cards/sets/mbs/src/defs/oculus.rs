use crate::ids::OCULUS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Oculus: When this creature dies, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OCULUS,
        "Oculus",
        "{1}{U}",
        &["Phyrexian", "Homunculus"],
        1,
        1,
    )
    .with_ability(
        Ability::when_dies(Effect::Optional {
            effect: Box::new(Effect::draw(1)),
        })
        .with_text("When this creature dies, you may draw a card."),
    )
}
