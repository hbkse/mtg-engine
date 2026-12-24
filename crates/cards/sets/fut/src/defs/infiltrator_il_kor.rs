use crate::ids::INFILTRATOR_IL_KOR;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Infiltrator il-Kor: Shadow (This creature can block or be blocked by only creatures with shadow.)
// Suspend 2—{1}{U} (Rather than cast this card from your hand, you may pay {1}{U} and exile it with two time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost. It has haste.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INFILTRATOR_IL_KOR,
        "Infiltrator il-Kor",
        "{4}{U}",
        &["Kor", "Rogue"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Shadow])
    .suspend(2, "{1}{U}")
}
