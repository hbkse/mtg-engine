use crate::ids::SHANODIN_DRYADS;
use mtg_engine_core::ability::Keyword::Forestwalk;
use mtg_engine_core::card::CardDefinition;

// Shanodin Dryads: Forestwalk (This creature can't be blocked as long as defending player controls a Forest.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHANODIN_DRYADS,
        "Shanodin Dryads",
        "{G}",
        &["Nymph", "Dryad"],
        1,
        1,
    )
    .with_keywords(&[Forestwalk])
}
