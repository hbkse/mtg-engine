use crate::helpers::*;
use crate::ids::RUSTVINE_CULTIVATOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Rustvine Cultivator: {T}: Put an oil counter on this creature.
// {T}, Remove an oil counter from this creature: Untap target land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUSTVINE_CULTIVATOR,
        "Rustvine Cultivator",
        "{G}",
        &["Phyrexian", "Elf", "Druid"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            put_counters(Objects::This, oil(), 1),
        )
        .with_text("{T}: Put an oil counter on this creature."),
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::RemoveCounters {
                    counter: oil(),
                    count: 1,
                },
            ],
            vec![TargetSpec::object(
                mtg_engine_core::target::ObjectFilter::permanent()
                    .with_type(mtg_engine_core::card::CardType::Land),
            )],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("{T}, Remove an oil counter from this creature: Untap target land."),
    )
}
