use crate::ids::KELDON_HALBERDIER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Keldon Halberdier: First strike
// Suspend 4—{R} (Rather than cast this card from your hand, you may pay {R} and exile it with four time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost. It has haste.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KELDON_HALBERDIER,
        "Keldon Halberdier",
        "{4}{R}",
        &["Human", "Warrior"],
        4,
        1,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .suspend(4, "{R}")
}
