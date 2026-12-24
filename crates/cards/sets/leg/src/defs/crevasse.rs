use crate::ids::CREVASSE;
use mtg_engine_core::ability::{Ability, Keyword, Restriction};
use mtg_engine_core::card::CardDefinition;

// Crevasse: Creatures with mountainwalk can be blocked as though they didn't have mountainwalk.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CREVASSE, "Crevasse", "{2}{R}").with_ability(Ability::Static(
        Restriction::can_be_blocked_as_though_without(Keyword::Mountainwalk),
    ))
}
