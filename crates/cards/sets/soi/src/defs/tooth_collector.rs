use crate::helpers::*;
use crate::ids::TOOTH_COLLECTOR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Tooth Collector: When this creature enters, target creature an opponent controls gets -1/-1 until end of turn.
// Delirium — At the beginning of each opponent's upkeep, if there are four or more card types among cards in your graveyard, target creature that player controls gets -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOOTH_COLLECTOR,
        "Tooth Collector",
        "{2}{B}",
        &["Human", "Rogue"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().opponent_controls()],
            Effect::pump(0, -1, -1),
        )
        .with_text("When this creature enters, target creature an opponent controls gets -1/-1 until end of turn."),
    )
    .with_ability(
        // Rule 603.4: an intervening "if".
        Ability::triggered_if(
            Trigger::step_begins(Step::Upkeep, Who::Opponent),
            delirium(),
            vec![TargetSpec::object(
                ObjectFilter::creature().triggering_player_controls(),
            )],
            Effect::pump(0, -1, -1),
        )
        .with_text("Delirium — At the beginning of each opponent's upkeep, if there are four or more card types among cards in your graveyard, target creature that player controls gets -1/-1 until end of turn."),
    )
}
