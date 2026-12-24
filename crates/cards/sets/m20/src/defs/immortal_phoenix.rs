use crate::ids::IMMORTAL_PHOENIX;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Immortal Phoenix: Flying (This creature can't be blocked except by creatures with flying or reach.)
// When this creature dies, return it to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IMMORTAL_PHOENIX,
        "Immortal Phoenix",
        "{4}{R}{R}",
        &["Phoenix"],
        5,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_dies(Effect::ReturnToHand(Objects::This))
            .with_text("When this creature dies, return it to its owner's hand."),
    )
}
