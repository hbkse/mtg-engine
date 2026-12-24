use crate::ids::SENTINEL_OF_THE_ETERNAL_WATCH;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Sentinel of the Eternal Watch: Vigilance (Attacking doesn't cause this creature to tap.)
// At the beginning of combat on each opponent's turn, tap target creature that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SENTINEL_OF_THE_ETERNAL_WATCH,
        "Sentinel of the Eternal Watch",
        "{5}{W}",
        &["Giant", "Soldier"],
        4,
        6,
    )
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::Opponent),
            vec![TargetSpec::object(
                ObjectFilter::creature().triggering_player_controls(),
            )],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("At the beginning of combat on each opponent's turn, tap target creature that player controls."),
    )
}
