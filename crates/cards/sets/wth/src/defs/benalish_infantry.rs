use crate::ids::BENALISH_INFANTRY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Benalish Infantry: Banding (Any creatures with banding, and up to one without, can attack in a band. Bands are blocked as a group. If any creatures with banding you control are blocking or being blocked by a creature, you divide that creature's combat damage, not its controller, among any of the creatures it's being blocked by or is blocking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BENALISH_INFANTRY,
        "Benalish Infantry",
        "{2}{W}",
        &["Human", "Soldier"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Banding])
}
