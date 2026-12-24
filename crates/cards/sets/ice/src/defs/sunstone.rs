use crate::helpers::ice_age::{prevent_all_combat_damage, snow_land};
use crate::helpers::*;
use crate::ids::SUNSTONE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;

// Sunstone: {2}, Sacrifice a snow land: Prevent all combat damage that would be dealt this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SUNSTONE, "Sunstone", "{3}").with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::SacrificeMatching(snow_land().you_control()),
            ],
            vec![],
            prevent_all_combat_damage(),
        )
        .with_text(
            "{2}, Sacrifice a snow land: Prevent all combat damage that would be dealt this turn.",
        ),
    )
}
