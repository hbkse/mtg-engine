use crate::helpers::*;
use crate::ids::REAVER_DRONE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};

// Reaver Drone: Devoid (This card has no color.)
// At the beginning of your upkeep, you lose 1 life unless you control another colorless creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(REAVER_DRONE, "Reaver Drone", "{B}", &["Eldrazi", "Drone"], 2, 1)
        .devoid()
        .with_ability(
            // Checked as the ability resolves.
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::when(
                    Condition::Not(Box::new(you_control_one(
                        creatures_you_control().colorless().other(),
                    ))),
                    Effect::LoseLife {
                        player: PlayerRef::Controller,
                        amount: Amount::Fixed(1),
                    },
                ),
            )
            .with_text("At the beginning of your upkeep, you lose 1 life unless you control another colorless creature."),
        )
}
