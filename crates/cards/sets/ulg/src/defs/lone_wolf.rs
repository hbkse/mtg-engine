use crate::helpers::*;
use crate::ids::LONE_WOLF;
use mtg_engine_core::card::CardDefinition;

// Lone Wolf: You may have this creature assign its combat damage as though it weren't blocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LONE_WOLF, "Lone Wolf", "{2}{G}", &["Wolf"], 2, 2)
        .with_ability(assigns_damage_as_though_unblocked())
}
