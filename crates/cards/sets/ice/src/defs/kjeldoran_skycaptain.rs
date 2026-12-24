use crate::ids::KJELDORAN_SKYCAPTAIN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Kjeldoran Skycaptain: Flying; first strike; banding (Any creatures with banding, and up to one without, can attack in a band. Bands are blocked as a group. If any creatures with banding you control are blocking or being blocked by a creature, you divide that creature's combat damage, not its controller, among any of the creatures it's being blocked by or is blocking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KJELDORAN_SKYCAPTAIN,
        "Kjeldoran Skycaptain",
        "{4}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying, Keyword::FirstStrike, Keyword::Banding])
}
