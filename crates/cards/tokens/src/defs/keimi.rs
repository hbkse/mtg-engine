use crate::helpers::drain;
use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

/// "Keimi, a legendary 3/3 black and green Frog creature token with
/// 'Whenever you cast an enchantment spell, each opponent loses 1 life and
/// you gain 1 life.'"
pub fn token() -> CardDefinition {
    creature("Keimi", &[Color::Black, Color::Green], &["Frog"], 3, 3)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::casts(
                    Who::You,
                    ObjectFilter::spell().with_type(CardType::Enchantment),
                ),
                vec![],
                drain(1),
            )
            .with_text(
                "Whenever you cast an enchantment spell, each opponent loses 1 life and you gain 1 life.",
            ),
        )
}
