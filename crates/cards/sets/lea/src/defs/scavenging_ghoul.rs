use crate::helpers::*;
use crate::ids::SCAVENGING_GHOUL;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::turn::Step;

// Scavenging Ghoul: At the beginning of each end step, put a corpse counter on this creature for each creature that died this turn.
// Remove a corpse counter from this creature: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCAVENGING_GHOUL,
        "Scavenging Ghoul",
        "{3}{B}",
        &["Zombie"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: named("corpse"),
                count: Amount::creatures_died_this_turn(),
            },
        )
        .with_text("At the beginning of each end step, put a corpse counter on this creature for each creature that died this turn."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::RemoveCounters {
                counter: named("corpse"),
                count: 1,
            }],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("Remove a corpse counter from this creature: Regenerate this creature."),
    )
}
