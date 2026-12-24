use crate::ids::JUVENILE_GLOOMWIDOW;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Juvenile Gloomwidow: Reach (This creature can block creatures with flying.)
// Wither (This deals damage to creatures in the form of -1/-1 counters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JUVENILE_GLOOMWIDOW,
        "Juvenile Gloomwidow",
        "{G}{G}",
        &["Spider"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Reach, Keyword::Wither])
}
