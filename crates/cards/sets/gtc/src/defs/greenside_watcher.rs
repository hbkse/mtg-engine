use crate::ids::GREENSIDE_WATCHER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Greenside Watcher: {T}: Untap target Gate.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GREENSIDE_WATCHER,
        "Greenside Watcher",
        "{1}{G}",
        &["Elf", "Druid"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Gate"),
            )],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("{T}: Untap target Gate."),
    )
}
