use crate::ids::SIRE_OF_INSANITY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::turn::Step;

// Sire of Insanity: At the beginning of each end step, each player discards their hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIRE_OF_INSANITY,
        "Sire of Insanity",
        "{4}{B}{R}",
        &["Demon"],
        6,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            Effect::Discard {
                player: PlayerRef::EachPlayer,
                count: None,
            },
        )
        .with_text("At the beginning of each end step, each player discards their hand."),
    )
}
