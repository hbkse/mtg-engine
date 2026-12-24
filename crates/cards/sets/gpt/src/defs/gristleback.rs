use crate::ids::GRISTLEBACK;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Gristleback: Bloodthirst 1 (If an opponent was dealt damage this turn, this creature enters with a +1/+1 counter on it.)
// Sacrifice this creature: You gain life equal to this creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRISTLEBACK,
        "Gristleback",
        "{2}{G}",
        &["Boar", "Beast"],
        2,
        2,
    )
    .with_ability(Ability::bloodthirst(1))
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![],
            // Its power as it last existed on the battlefield.
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("Sacrifice this creature: You gain life equal to this creature's power."),
    )
}
