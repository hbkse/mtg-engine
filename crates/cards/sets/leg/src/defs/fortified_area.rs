use crate::helpers::*;
use crate::ids::FORTIFIED_AREA;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Fortified Area: Wall creatures you control get +1/+0 and have banding. (Any creatures with banding, and up to one without, can attack in a band. Bands are blocked as a group. If any creatures with banding you control are blocking or being blocked by a creature, you divide that creature's combat damage, not its controller, among any of the creatures it's being blocked by or is blocking.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FORTIFIED_AREA, "Fortified Area", "{1}{W}{W}")
        .with_ability(Ability::anthem(
            creatures_you_control().subtype("Wall"),
            1,
            0,
        ))
        .with_ability(Ability::grant(
            creatures_you_control().subtype("Wall"),
            Keyword::Banding,
        ))
}
