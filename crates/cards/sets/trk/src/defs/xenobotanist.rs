use crate::helpers::*;
use crate::ids::XENOBOTANIST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Xenobotanist: {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        XENOBOTANIST,
        "Xenobotanist",
        "{1}{G}",
        &["Vulcan", "Scientist"],
        1,
        3,
    )
    .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
}
