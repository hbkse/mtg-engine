use crate::helpers::*;
use crate::ids::CRYPTOLITH_RITE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Cryptolith Rite: Creatures you control have "{T}: Add one mana of any color."
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CRYPTOLITH_RITE, "Cryptolith Rite", "{1}{G}").with_ability(
        Ability::Static(StaticAbility::GrantAbility {
            filter: creatures_you_control(),
            ability: Box::new(Ability::tap_for_mana_of_choice(&all_colors())),
        }),
    )
}
