use crate::helpers::*;
use crate::ids::VIASHINO_LASHCLAW;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Viashino Lashclaw: {T}, Discard a card: Creatures you control gain haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIASHINO_LASHCLAW,
        "Viashino Lashclaw",
        "{1}{R}",
        &["Lizard", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::DiscardCard],
            vec![],
            // Rule 611.2c: the creatures on the battlefield as it resolves.
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Haste),
        )
        .with_text("{T}, Discard a card: Creatures you control gain haste until end of turn."),
    )
}
