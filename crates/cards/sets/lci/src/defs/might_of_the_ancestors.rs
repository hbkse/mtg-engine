use crate::helpers::*;
use crate::ids::MIGHT_OF_THE_ANCESTORS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Might of the Ancestors: At the beginning of combat on your turn, target creature you control gets +2/+0 and gains vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MIGHT_OF_THE_ANCESTORS, "Might of the Ancestors", "{2}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![TargetSpec::object(creatures_you_control())],
                Effect::seq(vec![
                    Effect::pump(0, 2, 0),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Vigilance),
                ]),
            )
            .with_text("At the beginning of combat on your turn, target creature you control gets +2/+0 and gains vigilance until end of turn."),
        )
}
