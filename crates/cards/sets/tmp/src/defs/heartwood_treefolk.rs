use crate::ids::HEARTWOOD_TREEFOLK;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Heartwood Treefolk: Forestwalk (This creature can't be blocked as long as defending player controls a Forest.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEARTWOOD_TREEFOLK,
        "Heartwood Treefolk",
        "{2}{G}{G}",
        &["Treefolk"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Forestwalk])
}
