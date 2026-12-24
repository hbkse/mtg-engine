use crate::ids::PIKEMEN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Pikemen: First strike; banding (Any creatures with banding, and up to one without, can attack in a band. Bands are blocked as a group. If any creatures with banding you control are blocking or being blocked by a creature, you divide that creature's combat damage, not its controller, among any of the creatures it's being blocked by or is blocking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(PIKEMEN, "Pikemen", "{1}{W}", &["Human", "Soldier"], 1, 1)
        .with_keywords(&[Keyword::FirstStrike, Keyword::Banding])
}
