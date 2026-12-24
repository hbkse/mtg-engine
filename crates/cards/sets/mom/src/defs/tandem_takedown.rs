use crate::ids::TANDEM_TAKEDOWN;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Tandem Takedown: Up to two target creatures you control each get +1/+0 until end of turn. They each deal damage equal to their power to another target creature, planeswalker, or battle.
pub fn card() -> CardDefinition {
    let your_target = |i| ObjectFilter::creature().with(Predicate::IsTarget(i));
    CardDefinition::instant(TANDEM_TAKEDOWN, "Tandem Takedown", "{1}{G}{G}").spell(
        // "Up to two target creatures" as two optional targets, then the
        // other target, which can be neither of them.
        vec![
            TargetSpec::creature().you_control().optional(),
            TargetSpec::object(ObjectFilter::creature().you_control().other_than_target(0))
                .optional(),
            TargetSpec::object(
                ObjectFilter::permanent()
                    .any_type(&[CardType::Creature, CardType::Planeswalker, CardType::Battle])
                    .other_than_target(0)
                    .other_than_target(1),
            ),
        ],
        Effect::seq(vec![
            Effect::pump(0, 1, 0),
            Effect::pump(1, 1, 0),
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
        ]),
    )
}
