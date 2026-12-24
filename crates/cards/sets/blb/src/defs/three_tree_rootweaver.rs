use crate::helpers::*;
use crate::ids::THREE_TREE_ROOTWEAVER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Three Tree Rootweaver: {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THREE_TREE_ROOTWEAVER,
        "Three Tree Rootweaver",
        "{1}{G}",
        &["Mole", "Druid"],
        1,
        3,
    )
    .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
}
