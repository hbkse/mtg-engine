use crate::ids::MARROW_SHARDS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Marrow Shards: ({W/P} can be paid with either {W} or 2 life.)
// Marrow Shards deals 1 damage to each attacking creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MARROW_SHARDS, "Marrow Shards", "{W/P}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature().with(Predicate::Attacking)),
            amount: Amount::Fixed(1),
        },
    )
}
