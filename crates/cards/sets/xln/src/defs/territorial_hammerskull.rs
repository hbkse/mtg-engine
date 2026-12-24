use crate::ids::TERRITORIAL_HAMMERSKULL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Territorial Hammerskull: Whenever this creature attacks, tap target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TERRITORIAL_HAMMERSKULL,
        "Territorial Hammerskull",
        "{2}{W}",
        &["Dinosaur"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::creature().opponent_controls(),
            )],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("Whenever this creature attacks, tap target creature an opponent controls."),
    )
}
