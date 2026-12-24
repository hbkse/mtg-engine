use crate::helpers::ice_age::{prevent_all_combat_damage, snow};
use crate::ids::GLACIAL_CREVASSES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;

// Glacial Crevasses: Sacrifice a snow Mountain: Prevent all combat damage that would be dealt this turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GLACIAL_CREVASSES, "Glacial Crevasses", "{2}{R}").with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(snow("Mountain").you_control())],
            vec![],
            prevent_all_combat_damage(),
        )
        .with_text(
            "Sacrifice a snow Mountain: Prevent all combat damage that would be dealt this turn.",
        ),
    )
}
