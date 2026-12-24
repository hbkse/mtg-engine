use crate::helpers::*;
use crate::ids::WOLF_PACK;
use mtg_engine_core::card::CardDefinition;

// Wolf Pack: You may have this creature assign its combat damage as though it weren't blocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WOLF_PACK, "Wolf Pack", "{6}{G}{G}", &["Wolf"], 7, 6)
        .with_ability(assigns_damage_as_though_unblocked())
}
