use crate::ids::SETESSAN_PETITIONER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::Color;

// Setessan Petitioner: When this creature enters, you gain life equal to your devotion to green.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SETESSAN_PETITIONER,
        "Setessan Petitioner",
        "{1}{G}{G}",
        &["Human", "Druid"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Devotion(vec![Color::Green]),
        })
        .with_text("When this creature enters, you gain life equal to your devotion to green."),
    )
}
