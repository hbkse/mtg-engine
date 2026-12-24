use crate::helpers::*;
use crate::ids::UMARO_RAGING_YETI;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Umaro, Raging Yeti: Trample
// At the beginning of combat on your turn, choose one at random —
// • Other creatures you control get +3/+0 and gain trample until end of turn.
// • Discard your hand, then draw four cards.
// • Umaro deals 5 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UMARO_RAGING_YETI,
        "Umaro, Raging Yeti",
        "{5}{R}",
        &["Yeti", "Berserker"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Trample])
    .with_ability(
        // Rules 700.2b / 603.3c: the mode is chosen at random as the
        // ability is put on the stack.
        Ability::triggered_modal(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            None,
            vec![
                (
                    vec![],
                    pump_and_grant(
                        Objects::Matching(creatures_you_control().other()),
                        3,
                        0,
                        Trample,
                    ),
                ),
                (
                    vec![],
                    Effect::seq(vec![
                        Effect::Discard {
                            player: PlayerRef::Controller,
                            count: None,
                        },
                        Effect::draw(4),
                    ]),
                ),
                (vec![TargetSpec::any_target()], Effect::damage(5, 0)),
            ],
            false,
        )
        .modes_at_random()
        .with_text("At the beginning of combat on your turn, choose one at random —\n• Other creatures you control get +3/+0 and gain trample until end of turn.\n• Discard your hand, then draw four cards.\n• Umaro deals 5 damage to any target."),
    )
}
