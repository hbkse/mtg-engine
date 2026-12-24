use crate::helpers::*;
use crate::ids::HAZORETS_FAVOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Hazoret's Favor: At the beginning of combat on your turn, you may have target creature you control get +2/+0 and gain haste until end of turn. If you do, sacrifice it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HAZORETS_FAVOR, "Hazoret's Favor", "{2}{R}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(creatures_you_control())],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::pump(0, 2, 0),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
                    at_next_end_step(Effect::sacrifice(Objects::Target(0))),
                ])),
            },
        )
        .with_text("At the beginning of combat on your turn, you may have target creature you control get +2/+0 and gain haste until end of turn. If you do, sacrifice it at the beginning of the next end step."),
    )
}
