use crate::ids::GREAT_WALL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Great Wall: Creatures with plainswalk can be blocked as though they didn't have plainswalk.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GREAT_WALL, "Great Wall", "{2}{W}").with_ability(Ability::Static(
        Restriction::can_be_blocked_as_though_without(Keyword::Plainswalk),
    ))
}
