use crate::helpers::*;
use crate::ids::RIX_MAADI_REVELER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};

// Rix Maadi Reveler: Spectacle {2}{B}{R} (You may cast this spell for its spectacle cost rather than its mana cost if an opponent lost life this turn.)
// When this creature enters, discard a card, then draw a card. If this creature's spectacle cost was paid, instead discard your hand, then draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIX_MAADI_REVELER,
        "Rix Maadi Reveler",
        "{1}{R}",
        &["Human", "Shaman"],
        2,
        2,
    )
    .with_ability(Ability::spectacle("{2}{B}{R}"))
    .with_ability(
        Ability::when_enters(Effect::if_else(
            Condition::spectacle_cost_paid(),
            Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::Controller,
                    count: None,
                },
                Effect::draw(3),
            ]),
            Effect::seq(vec![discard(1), Effect::draw(1)]),
        ))
        .with_text("When this creature enters, discard a card, then draw a card. If this creature's spectacle cost was paid, instead discard your hand, then draw three cards."),
    )
}
