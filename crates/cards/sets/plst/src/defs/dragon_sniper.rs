use crate::ids::DRAGON_SNIPER;
use mtg_engine_core::ability::Keyword::{Deathtouch, Reach, Vigilance};
use mtg_engine_core::card::CardDefinition;

// Dragon Sniper: Reach, vigilance, deathtouch
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRAGON_SNIPER,
        "Dragon Sniper",
        "{G}",
        &["Human", "Archer"],
        1,
        1,
    )
    .with_keywords(&[Reach, Vigilance, Deathtouch])
}
