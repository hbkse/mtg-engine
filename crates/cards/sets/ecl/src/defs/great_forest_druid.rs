use crate::helpers::*;
use crate::ids::GREAT_FOREST_DRUID;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Great Forest Druid: {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GREAT_FOREST_DRUID,
        "Great Forest Druid",
        "{1}{G}",
        &["Treefolk", "Druid"],
        0,
        4,
    )
    .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
}
