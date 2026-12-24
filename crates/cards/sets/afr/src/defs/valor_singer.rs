use crate::helpers::creatures_you_control;
use crate::ids::VALOR_SINGER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Valor Singer: Combat Inspiration — At the beginning of combat on your turn, target creature you control gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VALOR_SINGER, "Valor Singer", "{2}{R}", &["Tiefling", "Bard"], 2, 3).with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(creatures_you_control())],
            Effect::pump(0, 1, 0),
        )
        .with_text("Combat Inspiration — At the beginning of combat on your turn, target creature you control gets +1/+0 until end of turn."),
    )
}
