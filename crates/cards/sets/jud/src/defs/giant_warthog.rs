use crate::ids::GIANT_WARTHOG;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Giant Warthog: Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GIANT_WARTHOG,
        "Giant Warthog",
        "{5}{G}",
        &["Boar", "Beast"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Trample])
}
