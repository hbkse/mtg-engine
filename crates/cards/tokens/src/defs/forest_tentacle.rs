use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::mana::Color;

/// A 3/3 green Forest Tentacle land creature token; rule 305.6: as a
/// Forest it has "{T}: Add {G}."
pub fn token() -> CardDefinition {
    creature(
        "Forest Tentacle",
        &[Color::Green],
        &["Forest", "Tentacle"],
        3,
        3,
    )
    .also_type(CardType::Land)
}
