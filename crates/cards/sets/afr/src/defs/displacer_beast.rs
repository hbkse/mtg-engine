use crate::helpers::*;
use crate::ids::DISPLACER_BEAST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Displacer Beast: When this creature enters, venture into the dungeon. (Enter the first room or advance to the next room.)
// Displacement — {3}{U}: Return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DISPLACER_BEAST,
        "Displacer Beast",
        "{2}{U}",
        &["Cat", "Beast"],
        3,
        2,
    )
    // Rule 701.49.
    .with_ability(
        Ability::when_enters(Effect::venture())
            .with_text("When this creature enters, venture into the dungeon."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{U}")],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("Displacement — {3}{U}: Return this creature to its owner's hand."),
    )
}
