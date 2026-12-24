use crate::helpers::*;
use crate::ids::PENDULUM_OF_PATTERNS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Pendulum of Patterns: When this artifact enters, you gain 3 life.
// {5}, {T}, Sacrifice this artifact: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PENDULUM_OF_PATTERNS, "Pendulum of Patterns", "{2}")
        .with_ability(
            Ability::when_enters(Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(3),
            })
            .with_text("When this artifact enters, you gain 3 life."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{5}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::draw(1),
            )
            .with_text("{5}, {T}, Sacrifice this artifact: Draw a card."),
        )
}
