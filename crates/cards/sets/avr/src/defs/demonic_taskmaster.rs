use crate::helpers::*;
use crate::ids::DEMONIC_TASKMASTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Demonic Taskmaster: Flying
// At the beginning of your upkeep, sacrifice a creature other than this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEMONIC_TASKMASTER,
        "Demonic Taskmaster",
        "{2}{B}",
        &["Demon"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::Controller,
                filter: creatures_you_control().other(),
                count: Amount::Fixed(1),
            },
        )
        .with_text(
            "At the beginning of your upkeep, sacrifice a creature other than this creature.",
        ),
    )
}
