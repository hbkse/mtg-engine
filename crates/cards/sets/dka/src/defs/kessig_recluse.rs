use crate::ids::KESSIG_RECLUSE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Kessig Recluse: Reach (This creature can block creatures with flying.)
// Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KESSIG_RECLUSE,
        "Kessig Recluse",
        "{2}{G}{G}",
        &["Spider"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Reach, Keyword::Deathtouch])
}
