use crate::ids::TOLARIAN_SERPENT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Tolarian Serpent: At the beginning of your upkeep, mill seven cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOLARIAN_SERPENT,
        "Tolarian Serpent",
        "{5}{U}{U}",
        &["Serpent"],
        7,
        7,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(7),
            },
        )
        .with_text("At the beginning of your upkeep, mill seven cards."),
    )
}
