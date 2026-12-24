use crate::ids::COOPERATION;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Cooperation: Enchant creature
// Enchanted creature has banding. (Any creatures with banding, and up to one without, can attack in a band. Bands are blocked as a group. If any creatures with banding a player controls are blocking or being blocked by a creature, that player divides that creature's combat damage, not its controller, among any of the creatures it's being blocked by or is blocking.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        COOPERATION,
        "Cooperation",
        "{2}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Banding))
}
