use crate::helpers::*;
use crate::ids::SPITFIRE_LAGAC;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};

// Spitfire Lagac: Landfall — Whenever a land you control enters, this creature deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPITFIRE_LAGAC,
        "Spitfire Lagac",
        "{3}{R}",
        &["Lizard"],
        3,
        4,
    )
    .with_ability(Ability::triggered(
        landfall(),
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Players(PlayerRef::EachOpponent),
            amount: Amount::Fixed(1),
        },
    ).with_text("Landfall — Whenever a land you control enters, this creature deals 1 damage to each opponent."))
}
