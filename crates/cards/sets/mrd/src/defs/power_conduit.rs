use crate::helpers::*;
use crate::ids::POWER_CONDUIT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::ActivatedAbility;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::SpellMode;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Power Conduit: {T}, Remove a counter from a permanent you control: Choose one —
// • Put a charge counter on target artifact.
// • Put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(POWER_CONDUIT, "Power Conduit", "{2}")
        // Rule 700.2a: the mode is chosen as it's activated.
        .with_ability(
            Ability::Activated(ActivatedAbility {
                modes: vec![
                    SpellMode::new(
                        vec![TargetSpec::object(artifact())],
                        put_counters(Objects::Target(0), named("charge"), 1),
                    ),
                    SpellMode::new(
                        vec![TargetSpec::creature()],
                        plus_one_counter_on(Objects::Target(0)),
                    ),
                ],
                ..ActivatedAbility::new(
                    vec![
                        Cost::Tap,
                        Cost::remove_counters_from(
                            ObjectFilter::permanent().you_control(),
                            None,
                            1,
                        ),
                    ],
                    vec![],
                    Effect::seq(vec![]),
                )
            })
            .with_text("{T}, Remove a counter from a permanent you control: Choose one —"),
        )
}
