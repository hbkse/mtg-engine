use crate::ids::DIVEBOMBER_GRIFFIN;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Divebomber Griffin: Flying
// {T}, Sacrifice this creature: It deals 3 damage to target attacking or blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DIVEBOMBER_GRIFFIN,
        "Divebomber Griffin",
        "{3}{W}{W}",
        &["Griffin"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::object(ObjectFilter::creature().any_of(vec![
                ObjectFilter::creature().attacking(),
                ObjectFilter::creature().is_blocking(),
            ]))],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(3),
            },
        )
        .with_text("{T}, Sacrifice this creature: It deals 3 damage to target attacking or blocking creature."),
    )
}
