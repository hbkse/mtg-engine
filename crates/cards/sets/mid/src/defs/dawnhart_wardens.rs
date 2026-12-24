use crate::helpers::*;
use crate::ids::DAWNHART_WARDENS;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::turn::Step;

// Dawnhart Wardens: Vigilance
// Coven — At the beginning of combat on your turn, if you control three or more creatures with different powers, creatures you control get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAWNHART_WARDENS,
        "Dawnhart Wardens",
        "{1}{G}{W}",
        &["Human", "Warlock"],
        3,
        3,
    )
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            coven(),
            vec![],
            pump_team(1, 0),
        )
        .with_text("Coven — At the beginning of combat on your turn, if you control three or more creatures with different powers, creatures you control get +1/+0 until end of turn."),
    )
}
