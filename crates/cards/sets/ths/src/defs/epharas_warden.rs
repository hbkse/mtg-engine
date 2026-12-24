use crate::ids::EPHARAS_WARDEN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ephara's Warden: {T}: Tap target creature with power 3 or less.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EPHARAS_WARDEN,
        "Ephara's Warden",
        "{3}{W}",
        &["Human", "Cleric"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().max_power(3))],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{T}: Tap target creature with power 3 or less."),
    )
}
