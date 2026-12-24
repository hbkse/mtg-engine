use crate::ids::PROVOKE_THE_TROLLS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Provoke the Trolls: Provoke the Trolls deals 3 damage to any target. If a creature is dealt damage this way, it gets +5/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PROVOKE_THE_TROLLS, "Provoke the Trolls", "{3}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::damage(3, 0).named("damaged"),
            // Rule 120.3: "dealt damage this way".
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature().among(Objects::named("damaged")),
                },
                Effect::pump(0, 5, 0),
            ),
        ]),
    )
}
