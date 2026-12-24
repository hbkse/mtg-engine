use crate::helpers::*;
use crate::ids::BURNING_FIST_MINOTAUR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Burning-Fist Minotaur: First strike
// {1}{R}, Discard a card: This creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BURNING_FIST_MINOTAUR,
        "Burning-Fist Minotaur",
        "{1}{R}",
        &["Minotaur", "Wizard"],
        2,
        1,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}"), Cost::DiscardCard],
            vec![],
            Effect::pump_self(2, 0),
        )
        .with_text("{1}{R}, Discard a card: This creature gets +2/+0 until end of turn."),
    )
}
