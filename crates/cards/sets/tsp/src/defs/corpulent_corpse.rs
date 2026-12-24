use crate::ids::CORPULENT_CORPSE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Corpulent Corpse: Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
// Suspend 5—{B} (Rather than cast this card from your hand, you may pay {B} and exile it with five time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost. It has haste.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CORPULENT_CORPSE,
        "Corpulent Corpse",
        "{5}{B}",
        &["Zombie"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Fear])
    .suspend(5, "{B}")
}
