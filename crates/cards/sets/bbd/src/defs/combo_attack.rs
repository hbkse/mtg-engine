use crate::ids::COMBO_ATTACK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Combo Attack: Two target creatures your team controls each deal damage equal to their power to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(COMBO_ATTACK, "Combo Attack", "{2}{G}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::creature()
                .you_control()
                .different_from_target(0),
            TargetSpec::creature().separate_word(),
        ],
        // Rule 120.4a: both deal their damage at the same time.
        Effect::DealDamage {
            from: Objects::Matching(ObjectFilter::creature().any_of(vec![
                ObjectFilter::creature().with(Predicate::IsTarget(0)),
                ObjectFilter::creature().with(Predicate::IsTarget(1)),
            ])),
            to: DamageTo::Target(2),
            amount: Amount::Quantity {
                of: Objects::DamageSource,
                what: Quantity::Power,
            },
        },
    )
}
