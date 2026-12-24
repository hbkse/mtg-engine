use crate::helpers::*;
use crate::ids::MULTANIS_HARMONY;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Multani's Harmony: Enchant creature
// Enchanted creature has "{T}: Add one mana of any color."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MULTANIS_HARMONY,
        "Multani's Harmony",
        "{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::tap_for_mana_of_choice(&all_colors())),
    }))
}
