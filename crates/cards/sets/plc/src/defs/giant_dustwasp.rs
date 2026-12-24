use crate::ids::GIANT_DUSTWASP;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Giant Dustwasp: Flying
// Suspend 4—{1}{G} (Rather than cast this card from your hand, you may pay {1}{G} and exile it with four time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost. It has haste.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GIANT_DUSTWASP,
        "Giant Dustwasp",
        "{3}{G}{G}",
        &["Insect"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .suspend(4, "{1}{G}")
}
