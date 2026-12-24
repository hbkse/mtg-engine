use crate::helpers::*;
use crate::ids::GHOST_TACTICIAN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Ghost Tactician: {W}, {T}, Discard a card: Creatures you control get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHOST_TACTICIAN,
        "Ghost Tactician",
        "{4}{W}",
        &["Spirit", "Spellshaper"],
        2,
        5,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap, Cost::DiscardCard],
            vec![],
            // Rule 611.2c: the creatures you control as it resolves.
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("{W}, {T}, Discard a card: Creatures you control get +1/+0 until end of turn."),
    )
}
