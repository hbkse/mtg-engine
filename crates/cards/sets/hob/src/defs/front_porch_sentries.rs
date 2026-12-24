use crate::helpers::*;
use crate::ids::FRONT_PORCH_SENTRIES;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Front Porch Sentries: When this creature dies, target creature an opponent controls gets -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FRONT_PORCH_SENTRIES,
        "Front Porch Sentries",
        "{1}{B}",
        &["Goblin", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::pump(0, -1, -1),
        )
        .with_text("When this creature dies, target creature an opponent controls gets -1/-1 until end of turn."),
    )
}
