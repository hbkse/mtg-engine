use crate::helpers::*;
use crate::ids::SKYSHIP_BUCCANEER;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Skyship Buccaneer: Flying. Raid — When this creature enters, if you attacked this turn, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYSHIP_BUCCANEER,
        "Skyship Buccaneer",
        "{3}{U}{U}",
        &["Human", "Pirate"],
        4,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        raid_etb(Effect::draw(1))
            .with_text("Raid — When this creature enters, if you attacked this turn, draw a card."),
    )
}
