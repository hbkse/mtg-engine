use crate::helpers::*;
use crate::ids::COMPONENT_POUCH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};

// Component Pouch: {T}, Remove a component counter from this artifact: Add two mana of different colors.
// {T}: Roll a d20.
// 1—9 | Put a component counter on this artifact.
// 10—20 | Put two component counters on this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(COMPONENT_POUCH, "Component Pouch", "{3}")
        .with_ability(mana_ability(
            vec![
                Cost::Tap,
                Cost::RemoveCounters {
                    counter: named("component"),
                    count: 1,
                },
            ],
            Effect::produce(ManaProduce::DifferentColors {
                options: all_colors(),
                counts: vec![1, 1],
            }),
        ))
        // Rule 706.3a.
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::roll_die(
                    20,
                    vec![
                        (1, 9, put_counters(Objects::This, named("component"), 1)),
                        (10, 20, put_counters(Objects::This, named("component"), 2)),
                    ],
                ),
            )
            .with_text("{T}: Roll a d20."),
        )
}
