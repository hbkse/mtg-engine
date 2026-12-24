use crate::ids::EPHEMERON;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Ephemeron: Flying
// Discard a card: Return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EPHEMERON, "Ephemeron", "{4}{U}{U}", &["Illusion"], 4, 4)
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
