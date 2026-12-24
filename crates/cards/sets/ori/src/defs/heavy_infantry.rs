use crate::helpers::*;
use crate::ids::HEAVY_INFANTRY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Heavy Infantry: When this creature enters, tap target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEAVY_INFANTRY,
        "Heavy Infantry",
        "{4}{W}",
        &["Human", "Soldier"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creatures())],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("When this creature enters, tap target creature an opponent controls."),
    )
}
