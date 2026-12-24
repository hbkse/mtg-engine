use crate::ids::WARPATH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Warpath: Warpath deals 3 damage to each blocking creature and each blocked creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WARPATH, "Warpath", "{3}{R}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature().any_of(vec![
                ObjectFilter::creature().with(Predicate::Blocked),
                ObjectFilter::creature().is_blocking(),
            ])),
            amount: Amount::Fixed(3),
        },
    )
}
