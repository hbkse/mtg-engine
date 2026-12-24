use crate::ids::DEADFALL;
use mtg_engine_core::ability::{Ability, Keyword, Restriction};
use mtg_engine_core::card::CardDefinition;

// Deadfall: Creatures with forestwalk can be blocked as though they didn't have forestwalk.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DEADFALL, "Deadfall", "{2}{G}").with_ability(Ability::Static(
        Restriction::can_be_blocked_as_though_without(Keyword::Forestwalk),
    ))
}
