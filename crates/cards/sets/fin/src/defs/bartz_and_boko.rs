use crate::ids::BARTZ_AND_BOKO;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bartz and Boko: Affinity for Birds (This spell costs {1} less to cast for each Bird you control.)
// When Bartz and Boko enters, each other Bird you control deals damage equal to its power to target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BARTZ_AND_BOKO,
        "Bartz and Boko",
        "{3}{G}{G}",
        &["Human", "Bird"],
        4,
        3,
    )
    .legendary()
    .with_ability(Ability::Affinity(
        ObjectFilter::permanent().subtype("Bird").you_control(),
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().opponent_controls()],
            // Rule 120.4a: each deals its damage at the same time.
            Effect::DealDamage {
                from: Objects::Matching(
                    ObjectFilter::permanent()
                        .subtype("Bird")
                        .you_control()
                        .other(),
                ),
                to: DamageTo::Target(0),
                amount: Amount::Quantity {
                    of: Objects::DamageSource,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("When Bartz and Boko enters, each other Bird you control deals damage equal to its power to target creature an opponent controls."),
    )
}
