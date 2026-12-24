use crate::ids::KNIGHTS_OF_THORN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Knights of Thorn: Protection from red; banding (Any creatures with banding, and up to one without, can attack in a band. Bands are blocked as a group. If any creatures with banding you control are blocking or being blocked by a creature, you divide that creature's combat damage, not its controller, among any of the creatures it's being blocked by or is blocking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNIGHTS_OF_THORN,
        "Knights of Thorn",
        "{3}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Red),
    ))
    .with_keywords(&[Keyword::Banding])
}
