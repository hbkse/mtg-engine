use crate::helpers::*;
use crate::ids::MAKINDI_OX;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Makindi Ox: Landfall — Whenever a land you control enters, tap target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MAKINDI_OX, "Makindi Ox", "{4}{W}", &["Ox"], 4, 4).with_ability(
        Ability::triggered(
            landfall(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("Landfall — Whenever a land you control enters, tap target creature an opponent controls."),
    )
}
