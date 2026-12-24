use crate::helpers::*;
use crate::ids::RADIANT_EPICURE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Radiant Epicure: Converge — When this creature enters, each opponent loses X life and you gain X life, where X is the number of colors of mana spent to cast this spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RADIANT_EPICURE, "Radiant Epicure", "{4}{B}", &["Vampire", "Wizard"], 5, 5)
        .with_ability(
            // Rule 400.7d: the permanent remembers the mana spent on its spell.
            Ability::when_enters(Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::EachOpponent,
                    amount: colors_spent(),
                },
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: colors_spent(),
                },
            ]))
            .with_text("Converge — When this creature enters, each opponent loses X life and you gain X life, where X is the number of colors of mana spent to cast this spell."),
        )
}
