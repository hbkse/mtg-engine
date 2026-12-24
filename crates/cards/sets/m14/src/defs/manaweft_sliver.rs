use crate::helpers::*;
use crate::ids::MANAWEFT_SLIVER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Manaweft Sliver: Sliver creatures you control have "{T}: Add one mana of any color."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MANAWEFT_SLIVER,
        "Manaweft Sliver",
        "{1}{G}",
        &["Sliver"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().subtype("Sliver"),
        ability: Box::new(Ability::tap_for_mana_of_choice(&all_colors())),
    }))
}
