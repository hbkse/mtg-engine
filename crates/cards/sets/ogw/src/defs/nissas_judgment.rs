use crate::ids::NISSAS_JUDGMENT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::{Amount, DamageTo, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Nissa's Judgment: Support 2. (Put a +1/+1 counter on each of up to two target creatures.)
// Choose up to one target creature an opponent controls. Each creature you control with a +1/+1 counter on it deals damage equal to its power to that creature.
pub fn card() -> CardDefinition {
    // Rule 701.41a: the support targets come first (0 and 1).
    let mut targets = TargetSpec::support(2, false);
    targets.extend([TargetSpec::creature()
        .opponent_controls()
        .optional()
        .separate_word()]);
    CardDefinition::sorcery(NISSAS_JUDGMENT, "Nissa's Judgment", "{4}{G}").spell(
        targets,
        Effect::seq(vec![
            Effect::support(2),
            Effect::DealDamage {
                from: Objects::Matching(
                    ObjectFilter::creature()
                        .you_control()
                        .with_counter(CounterKind::PlusOnePlusOne),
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
