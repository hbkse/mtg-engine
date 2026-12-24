use crate::ids::DURKWOOD_BALOTH;
use mtg_engine_core::card::CardDefinition;

// Durkwood Baloth: Suspend 5—{G} (Rather than cast this card from your hand, you may pay {G} and exile it with five time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost. It has haste.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DURKWOOD_BALOTH,
        "Durkwood Baloth",
        "{4}{G}{G}",
        &["Beast"],
        5,
        5,
    )
    .suspend(5, "{G}")
}
