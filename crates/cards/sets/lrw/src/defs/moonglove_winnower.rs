use crate::ids::MOONGLOVE_WINNOWER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Moonglove Winnower: Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOONGLOVE_WINNOWER,
        "Moonglove Winnower",
        "{3}{B}",
        &["Elf", "Rogue"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Deathtouch])
}
