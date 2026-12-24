use crate::helpers::*;
use crate::ids::SUSUR_SECUNDI_VOID_ALTAR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::mana::ManaType::Black;

// Susur Secundi, Void Altar: This land enters tapped.
// {T}: Add {B}.
// Station (Tap another creature you control: Put charge counters equal to its power on this Planet. Station only as a sorcery.)
// 12+ | {1}{B}, {T}, Pay 2 life, Sacrifice a creature: Draw cards equal to the sacrificed creature's power. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    planet(
        SUSUR_SECUNDI_VOID_ALTAR,
        "Susur Secundi, Void Altar",
        Black,
        vec![Ability::activated_sorcery(
            vec![
                mana("{1}{B}"),
                Cost::Tap,
                Cost::PayLife(2),
                Cost::SacrificeMatching(creatures_you_control()),
            ],
            vec![],
            // The sacrificed creature's power as it last existed (608.2h).
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::Quantity {
                    of: Objects::PaidForCost,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("{1}{B}, {T}, Pay 2 life, Sacrifice a creature: Draw cards equal to the sacrificed creature's power. Activate only as a sorcery.")],
    )
}
