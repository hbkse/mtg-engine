use crate::ids::JUKAI_MESSENGER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Jukai Messenger: Forestwalk (This creature can't be blocked as long as defending player controls a Forest.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JUKAI_MESSENGER,
        "Jukai Messenger",
        "{G}",
        &["Human", "Monk"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Forestwalk])
}
