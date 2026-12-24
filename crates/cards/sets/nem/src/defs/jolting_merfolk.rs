use crate::ids::JOLTING_MERFOLK;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Jolting Merfolk: Fading 4 (This creature enters with four fade counters on it. At the beginning of your upkeep, remove a fade counter from it. If you can't, sacrifice it.)
// Remove a fade counter from this creature: Tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JOLTING_MERFOLK,
        "Jolting Merfolk",
        "{2}{U}{U}",
        &["Merfolk"],
        2,
        2,
    )
    .fading(4)
    .with_ability(
        Ability::activated(
            vec![Cost::RemoveCounters {
                counter: CounterKind::fade(),
                count: 1,
            }],
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("Remove a fade counter from this creature: Tap target creature."),
    )
}
