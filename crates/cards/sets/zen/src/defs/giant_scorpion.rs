use crate::ids::GIANT_SCORPION;
use mtg_engine_core::ability::Keyword::Deathtouch;
use mtg_engine_core::card::CardDefinition;

// Giant Scorpion: Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GIANT_SCORPION,
        "Giant Scorpion",
        "{2}{B}",
        &["Scorpion"],
        1,
        3,
    )
    .with_keywords(&[Deathtouch])
}
