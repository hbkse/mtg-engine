use crate::ids::FEROCIFICATION;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Haste, Menace},
    Trigger, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Ferocification: At the beginning of combat on your turn, choose one —
// • Target creature you control gets +2/+0 until end of turn.
// • Target creature you control gains menace and haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FEROCIFICATION, "Ferocification", "{2}{R}").with_ability(
        Ability::triggered_modal(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            None,
            vec![
                (
                    vec![TargetSpec::creature().you_control()],
                    Effect::pump(0, 2, 0),
                ),
                (
                    vec![TargetSpec::creature().you_control()],
                    Effect::seq(vec![
                        Effect::gain_keyword(Objects::Target(0), Menace),
                        Effect::gain_keyword(Objects::Target(0), Haste),
                    ]),
                ),
            ],
            false,
        )
        .with_text("At the beginning of combat on your turn, choose one —\n• Target creature you control gets +2/+0 until end of turn.\n• Target creature you control gains menace and haste until end of turn."),
    )
}
