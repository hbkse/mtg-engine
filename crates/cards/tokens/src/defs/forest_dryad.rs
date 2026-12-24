use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::mana::Color;

/// A 1/1 green Forest Dryad land creature token; rule 305.6: as a Forest it
/// has "{T}: Add {G}." (and, a creature, summoning sickness, 302.6).
pub fn token() -> CardDefinition {
    creature("Forest Dryad", &[Color::Green], &["Forest", "Dryad"], 1, 1).also_type(CardType::Land)
}
