use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

/// Redwing: a legendary 1/1 blue Bird Scout with flying and "Whenever
/// Redwing attacks, surveil 1."
pub fn token() -> CardDefinition {
    creature("Redwing", &[Color::Blue], &["Bird", "Scout"], 1, 1)
        .legendary()
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered(Trigger::this_attacks(), vec![], Effect::surveil(1))
                .with_text("Whenever Redwing attacks, surveil 1."),
        )
}
