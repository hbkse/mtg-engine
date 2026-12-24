use crate::helpers::*;
use crate::ids::DAVENANT_TRAPPER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// D'Avenant Trapper: Whenever you cast a historic spell, tap target creature an opponent controls. (Artifacts, legendaries, and Sagas are historic.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAVENANT_TRAPPER,
        "D'Avenant Trapper",
        "{2}{W}",
        &["Human", "Archer"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            historic_spell_cast(),
            vec![TargetSpec::object(
                ObjectFilter::creature().opponent_controls(),
            )],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("Whenever you cast a historic spell, tap target creature an opponent controls."),
    )
}
