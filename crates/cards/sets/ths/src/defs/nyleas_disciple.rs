use crate::ids::NYLEAS_DISCIPLE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::Color;

// Nylea's Disciple: When this creature enters, you gain life equal to your devotion to green.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NYLEAS_DISCIPLE,
        "Nylea's Disciple",
        "{2}{G}{G}",
        &["Centaur", "Archer"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Devotion(vec![Color::Green]),
        })
        .with_text("When this creature enters, you gain life equal to your devotion to green."),
    )
}
