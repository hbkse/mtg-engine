use crate::helpers::*;
use crate::ids::KJELDORAN_KNIGHT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Kjeldoran Knight: Banding (Any creatures with banding, and up to one without, can attack in a band. Bands are blocked as a group. If any creatures with banding you control are blocking or being blocked by a creature, you divide that creature's combat damage, not its controller, among any of the creatures it's being blocked by or is blocking.)
// {1}{W}: This creature gets +1/+0 until end of turn.
// {W}{W}: This creature gets +0/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KJELDORAN_KNIGHT,
        "Kjeldoran Knight",
        "{W}{W}",
        &["Human", "Knight"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Banding])
    .with_ability(
        Ability::activated(vec![mana("{1}{W}")], vec![], Effect::pump_self(1, 0))
            .with_text("{1}{W}: This creature gets +1/+0 until end of turn."),
    )
    .with_ability(
        Ability::activated(vec![mana("{W}{W}")], vec![], Effect::pump_self(0, 2))
            .with_text("{W}{W}: This creature gets +0/+2 until end of turn."),
    )
}
