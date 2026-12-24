use crate::helpers::*;
use crate::ids::BUMI_BASH;
use mtg_engine_core::card::{CardDefinition, CardType::Land, Supertype};
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Bumi Bash: Choose one —
// • Bumi Bash deals damage equal to the number of lands you control to target creature.
// • Destroy target land creature or nonbasic land.
pub fn card() -> CardDefinition {
    let lands = ObjectFilter::permanent().with_type(Land);
    CardDefinition::sorcery(BUMI_BASH, "Bumi Bash", "{3}{R}").modal(vec![
        (
            vec![TargetSpec::creature()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: count(lands.clone().you_control()),
            },
        ),
        (
            // "Land creature": both types, two predicates (one type
            // predicate means "at least one of").
            vec![TargetSpec::object(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::creature().with(Predicate::Type(vec![Land])),
                lands.not_supertype(Supertype::Basic),
            ]))],
            Effect::Destroy(Objects::Target(0)),
        ),
    ])
}
