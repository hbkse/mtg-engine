use crate::ids::NOBLE_ELEPHANT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Noble Elephant: Trample; banding (Any creatures with banding, and up to one without, can attack in a band. Bands are blocked as a group. If any creatures with banding you control are blocking or being blocked by a creature, you divide that creature's combat damage, not its controller, among any of the creatures it's being blocked by or is blocking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NOBLE_ELEPHANT,
        "Noble Elephant",
        "{3}{W}",
        &["Elephant"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Trample, Keyword::Banding])
}
