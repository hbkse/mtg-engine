use crate::helpers::*;
use crate::ids::TONIC_PEDDLER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Tonic Peddler: {W}, {T}, Discard a card: Target player gains 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TONIC_PEDDLER,
        "Tonic Peddler",
        "{1}{W}",
        &["Human", "Spellshaper"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap, Cost::DiscardCard],
            vec![TargetSpec::player()],
            Effect::GainLife {
                player: PlayerRef::Target(0),
                amount: Amount::Fixed(3),
            },
        )
        .with_text("{W}, {T}, Discard a card: Target player gains 3 life."),
    )
}
