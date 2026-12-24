use crate::helpers::*;
use crate::ids::TOPPLEGEIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Topplegeist: Flying
// When this creature enters, tap target creature an opponent controls.
// Delirium — At the beginning of each opponent's upkeep, if there are four or more card types among cards in your graveyard, tap target creature that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TOPPLEGEIST, "Topplegeist", "{W}", &["Spirit"], 1, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(opponents_creature())],
                Effect::Tap(Objects::Target(0)),
            )
            .with_text("When this creature enters, tap target creature an opponent controls."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::Upkeep, Who::Opponent),
                delirium(),
                vec![TargetSpec::object(
                    ObjectFilter::creature().triggering_player_controls(),
                )],
                Effect::Tap(Objects::Target(0)),
            )
            .with_text("Delirium — At the beginning of each opponent's upkeep, if there are four or more card types among cards in your graveyard, tap target creature that player controls."),
        )
}
