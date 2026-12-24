use crate::ids::SHINRA_REINFORCEMENTS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Shinra Reinforcements: When this creature enters, mill three cards and you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHINRA_REINFORCEMENTS,
        "Shinra Reinforcements",
        "{2}{B}",
        &["Human", "Soldier"],
        2,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(3),
            },
            Effect::gain_life(3),
        ]))
        .with_text("When this creature enters, mill three cards and you gain 3 life."),
    )
}
