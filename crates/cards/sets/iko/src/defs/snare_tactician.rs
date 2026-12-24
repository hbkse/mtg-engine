use crate::helpers::*;
use crate::ids::SNARE_TACTICIAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Snare Tactician: Whenever you cycle a card, tap target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SNARE_TACTICIAN,
        "Snare Tactician",
        "{2}{W}",
        &["Human", "Soldier"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            you_cycle(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("Whenever you cycle a card, tap target creature an opponent controls."),
    )
}
