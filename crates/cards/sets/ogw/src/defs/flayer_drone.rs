use crate::helpers::*;
use crate::ids::FLAYER_DRONE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Flayer Drone: Devoid (This card has no color.)
// First strike
// Whenever another colorless creature you control enters, target opponent loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLAYER_DRONE,
        "Flayer Drone",
        "{1}{B}{R}",
        &["Eldrazi", "Drone"],
        3,
        1,
    )
    .devoid()
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().colorless().other()),
            vec![TargetSpec::opponent()],
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: Amount::Fixed(1),
            },
        )
        .with_text(
            "Whenever another colorless creature you control enters, target opponent loses 1 life.",
        ),
    )
}
