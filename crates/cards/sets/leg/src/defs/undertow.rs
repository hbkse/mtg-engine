use crate::ids::UNDERTOW;
use mtg_engine_core::ability::{Ability, Keyword, Restriction};
use mtg_engine_core::card::CardDefinition;

// Undertow: Creatures with islandwalk can be blocked as though they didn't have islandwalk.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(UNDERTOW, "Undertow", "{2}{U}").with_ability(Ability::Static(
        Restriction::can_be_blocked_as_though_without(Keyword::Islandwalk),
    ))
}
