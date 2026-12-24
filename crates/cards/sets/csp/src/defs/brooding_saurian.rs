use crate::ids::BROODING_SAURIAN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};
use mtg_engine_core::turn::Step;

// Brooding Saurian: At the beginning of each end step, each player gains control of all nontoken permanents they own.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BROODING_SAURIAN,
        "Brooding Saurian",
        "{2}{G}{G}",
        &["Lizard"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::GainControl {
                    what: Objects::Matching(
                        ObjectFilter::permanent()
                            .token(false)
                            .owned_by(ControllerFilter::ThatPlayer),
                    ),
                    player: PlayerRef::ThatPlayer,
                    until_end_of_turn: false,
                }),
            },
        )
        .with_text("At the beginning of each end step, each player gains control of all nontoken permanents they own."),
    )
}
