use mtg_engine_core::card::{CardDefinition, CardType};

/// An Everywhere land token: "This land is a Plains, Island, Swamp,
/// Mountain, and Forest." Rule 305.6 gives it the five intrinsic mana
/// abilities.
pub fn token() -> CardDefinition {
    let mut token = CardDefinition::artifact_token(
        "Everywhere",
        &["Plains", "Island", "Swamp", "Mountain", "Forest"],
    );
    token.types = vec![CardType::Land];
    token
}
