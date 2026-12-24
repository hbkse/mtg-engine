use crate::ids::MARAUDING_BLIGHT_PRIEST;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Marauding Blight-Priest: Whenever you gain life, each opponent loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARAUDING_BLIGHT_PRIEST,
        "Marauding Blight-Priest",
        "{2}{B}",
        &["Vampire", "Cleric"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            Effect::LoseLife {
                player: PlayerRef::EachOpponent,
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Whenever you gain life, each opponent loses 1 life."),
    )
}
