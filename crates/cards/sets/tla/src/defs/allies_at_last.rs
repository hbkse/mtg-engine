use crate::ids::ALLIES_AT_LAST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Allies at Last: Affinity for Allies (This spell costs {1} less to cast for each Ally you control.)
// Up to two target creatures you control each deal damage equal to their power to target creature an opponent controls.
pub fn card() -> CardDefinition {
    let your_target = |i| ObjectFilter::creature().with(Predicate::IsTarget(i));
    CardDefinition::instant(ALLIES_AT_LAST, "Allies at Last", "{2}{G}")
        .with_ability(Ability::Affinity(
            ObjectFilter::permanent().subtype("Ally").you_control(),
        ))
        .spell(
            vec![
                TargetSpec::creature().you_control().optional(),
                TargetSpec::creature().you_control().optional(),
                TargetSpec::creature().opponent_controls().separate_word(),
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
