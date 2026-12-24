use crate::ids::ROGUE_REFINER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Rogue Refiner: When this creature enters, draw a card and you get {E}{E} (two energy counters).
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROGUE_REFINER,
        "Rogue Refiner",
        "{1}{G}{U}",
        &["Human", "Rogue"],
        3,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::draw(1),
            Effect::energy(PlayerRef::Controller, 2),
        ]))
        .with_text(
            "When this creature enters, draw a card and you get {E}{E} (two energy counters).",
        ),
    )
}
