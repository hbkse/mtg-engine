use crate::helpers::*;
use crate::ids::TIMBER_PROTECTOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Timber Protector: Other Treefolk creatures you control get +1/+1.
// Other Treefolk and Forests you control have indestructible.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIMBER_PROTECTOR,
        "Timber Protector",
        "{4}{G}",
        &["Treefolk", "Warrior"],
        4,
        6,
    )
    .with_ability(Ability::anthem(
        creatures_you_control().subtype("Treefolk").other(),
        1,
        1,
    ))
    .with_ability(Ability::grant(
        ObjectFilter::permanent()
            .subtype("Treefolk")
            .subtype("Forest")
            .you_control()
            .other(),
        Keyword::Indestructible,
    ))
}
