use crate::ids::LADY_ZHURONG_WARRIOR_QUEEN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Lady Zhurong, Warrior Queen: Horsemanship (This creature can't be blocked except by creatures with horsemanship.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LADY_ZHURONG_WARRIOR_QUEEN,
        "Lady Zhurong, Warrior Queen",
        "{4}{G}",
        &["Human", "Soldier", "Warrior"],
        4,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Horsemanship])
}
