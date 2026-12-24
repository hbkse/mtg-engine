use crate::ids::COORDINATED_CLOBBERING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Coordinated Clobbering: Tap one or two target untapped creatures you control. They each deal damage equal to their power to target creature an opponent controls.
pub fn card() -> CardDefinition {
    let your_target = |i| ObjectFilter::creature().with(Predicate::IsTarget(i));
    let yours =
        || Objects::Matching(ObjectFilter::creature().any_of(vec![your_target(0), your_target(1)]));
    CardDefinition::sorcery(COORDINATED_CLOBBERING, "Coordinated Clobbering", "{G}").spell(
        vec![
            TargetSpec::object(ObjectFilter::creature().you_control().tapped(false)),
            TargetSpec::object(ObjectFilter::creature().you_control().tapped(false)).optional(),
            TargetSpec::creature().opponent_controls().separate_word(),
        ],
        Effect::seq(vec![
            Effect::Tap(yours()),
            // Rule 120.4a: both deal their damage at the same time.
            Effect::DealDamage {
                from: yours(),
                to: DamageTo::Target(2),
                amount: Amount::Quantity {
                    of: Objects::DamageSource,
                    what: Quantity::Power,
                },
            },
        ]),
    )
}
