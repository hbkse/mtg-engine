use crate::helpers::*;
use crate::ids::VEDALKEN_MESMERIST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Vedalken Mesmerist: Whenever this creature attacks, target creature an opponent controls gets -2/-0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VEDALKEN_MESMERIST,
        "Vedalken Mesmerist",
        "{1}{U}",
        &["Vedalken", "Wizard"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::pump(0, -2, 0),
        )
        .with_text("Whenever this creature attacks, target creature an opponent controls gets -2/-0 until end of turn."),
    )
}
