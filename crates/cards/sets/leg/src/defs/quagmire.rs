use crate::ids::QUAGMIRE;
use mtg_engine_core::ability::{Ability, Keyword, Restriction};
use mtg_engine_core::card::CardDefinition;

// Quagmire: Creatures with swampwalk can be blocked as though they didn't have swampwalk.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(QUAGMIRE, "Quagmire", "{2}{B}").with_ability(Ability::Static(
        Restriction::can_be_blocked_as_though_without(Keyword::Swampwalk),
    ))
}
