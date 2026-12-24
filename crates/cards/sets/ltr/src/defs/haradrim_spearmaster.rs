use crate::helpers::*;
use crate::ids::HARADRIM_SPEARMASTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Haradrim Spearmaster: Reach
// At the beginning of combat on your turn, another target creature you control gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HARADRIM_SPEARMASTER, "Haradrim Spearmaster", "{2}{R}", &["Human", "Warrior"], 2, 3)
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(creatures_you_control().other())],
            Effect::pump(0, 1, 0),
        )
        .with_text("At the beginning of combat on your turn, another target creature you control gets +1/+0 until end of turn."),
    )
}
