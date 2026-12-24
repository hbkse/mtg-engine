use crate::ids::VOLUNTEER_RESERVES;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Volunteer Reserves: Banding (Any creatures with banding, and up to one without, can attack in a band. Bands are blocked as a group. If any creatures with banding you control are blocking or being blocked by a creature, you divide that creature's combat damage, not its controller, among any of the creatures it's being blocked by or is blocking.)
// Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOLUNTEER_RESERVES,
        "Volunteer Reserves",
        "{1}{W}",
        &["Human", "Soldier"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Banding])
    .with_ability(Ability::cumulative_upkeep("{1}"))
}
