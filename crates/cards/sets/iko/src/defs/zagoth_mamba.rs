use crate::helpers::*;
use crate::ids::ZAGOTH_MAMBA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Zagoth Mamba: Whenever this creature mutates, target creature an opponent controls gets -2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZAGOTH_MAMBA,
        "Zagoth Mamba",
        "{B}",
        &["Nightmare", "Snake"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_mutates(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::pump(0, -2, -2),
        )
        .with_text("Whenever this creature mutates, target creature an opponent controls gets -2/-2 until end of turn."),
    )
}
