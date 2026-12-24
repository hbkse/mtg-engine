use crate::ids::MIRE_TRITON;
use mtg_engine_core::ability::{Ability, Keyword::Deathtouch};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Mire Triton: Deathtouch
// When this creature enters, mill two cards and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MIRE_TRITON,
        "Mire Triton",
        "{1}{B}",
        &["Zombie", "Merfolk"],
        2,
        1,
    )
    .with_keywords(&[Deathtouch])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(2),
            },
            Effect::gain_life(2),
        ]))
        .with_text("When this creature enters, mill two cards and you gain 2 life."),
    )
}
