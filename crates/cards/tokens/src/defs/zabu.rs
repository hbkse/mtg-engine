use crate::helpers::{landfall, plus_one_counter};
use crate::tokens::creature;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::Color;

/// Zabu: a legendary 2/2 green Cat with "Landfall — Whenever a land you
/// control enters, put a +1/+1 counter on Zabu."
pub fn token() -> CardDefinition {
    creature("Zabu", &[Color::Green], &["Cat"], 2, 2)
        .legendary()
        .with_ability(
            Ability::triggered(landfall(), vec![], plus_one_counter(Objects::This)).with_text(
                "Landfall — Whenever a land you control enters, put a +1/+1 counter on Zabu.",
            ),
        )
}
