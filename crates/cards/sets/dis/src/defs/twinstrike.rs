use crate::helpers::*;
use crate::ids::TWINSTRIKE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Twinstrike: Twinstrike deals 2 damage to each of two target creatures.
// Hellbent — Destroy those creatures instead if you have no cards in hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TWINSTRIKE, "Twinstrike", "{3}{B}{R}").spell(
        vec![TargetSpec::creature().exactly(Amount::Fixed(2))],
        Effect::if_else(
            hellbent(),
            Effect::Destroy(Objects::EachTarget),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Fixed(2),
            },
        ),
    )
}
