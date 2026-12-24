use crate::ids::SKYWING_AVEN;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Skywing Aven: Flying
// Discard a card: Return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYWING_AVEN,
        "Skywing Aven",
        "{2}{U}",
        &["Bird", "Soldier"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::DiscardCard],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("Discard a card: Return this creature to its owner's hand."),
    )
}
