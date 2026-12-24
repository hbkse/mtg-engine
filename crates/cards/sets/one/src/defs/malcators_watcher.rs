use crate::ids::MALCATORS_WATCHER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Malcator's Watcher: Flying, vigilance
// When this creature dies, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MALCATORS_WATCHER,
        "Malcator's Watcher",
        "{1}{U}",
        &["Phyrexian", "Drone"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(
        Ability::when_dies(Effect::draw(1)).with_text("When this creature dies, draw a card."),
    )
}
