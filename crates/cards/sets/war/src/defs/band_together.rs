use crate::ids::BAND_TOGETHER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Band Together: Up to two target creatures you control each deal damage equal to their power to another target creature.
pub fn card() -> CardDefinition {
    let your_target = |i| ObjectFilter::creature().with(Predicate::IsTarget(i));
    CardDefinition::instant(BAND_TOGETHER, "Band Together", "{2}{G}").spell(
        // "Up to two target creatures you control" as two optional targets,
        // then the other target, which can be neither of them.
        vec![
            TargetSpec::creature().you_control().optional(),
            TargetSpec::object(ObjectFilter::creature().you_control().other_than_target(0))
                .optional(),
            TargetSpec::object(
                ObjectFilter::creature()
                    .other_than_target(0)
                    .other_than_target(1),
            ),
        ],
        // Rule 120.4a: both deal their damage at the same time.
        Effect::DealDamage {
            from: Objects::Matching(
                ObjectFilter::creature().any_of(vec![your_target(0), your_target(1)]),
            ),
            to: DamageTo::Target(2),
            amount: Amount::Quantity {
                of: Objects::DamageSource,
                what: Quantity::Power,
            },
        },
    )
}
