use crate::helpers::*;
use crate::ids::LUX_CANNON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Lux Cannon: {T}: Put a charge counter on this artifact.
// {T}, Remove three charge counters from this artifact: Destroy target permanent.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LUX_CANNON, "Lux Cannon", "{4}")
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                put_counters(Objects::This, named("charge"), 1),
            )
            .with_text("{T}: Put a charge counter on this artifact."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Tap,
                    Cost::RemoveCounters {
                        counter: named("charge"),
                        count: 3,
                    },
                ],
                vec![TargetSpec::object(ObjectFilter::permanent())],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text(
                "{T}, Remove three charge counters from this artifact: Destroy target permanent.",
            ),
        )
}
