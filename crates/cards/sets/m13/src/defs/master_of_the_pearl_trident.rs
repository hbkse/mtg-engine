use crate::ids::MASTER_OF_THE_PEARL_TRIDENT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Master of the Pearl Trident: Other Merfolk creatures you control get +1/+1 and have islandwalk. (They can't be blocked as long as defending player controls an Island.)
pub fn card() -> CardDefinition {
    let merfolk = || {
        ObjectFilter::creature()
            .subtype("Merfolk")
            .you_control()
            .other()
    };
    CardDefinition::creature(
        MASTER_OF_THE_PEARL_TRIDENT,
        "Master of the Pearl Trident",
        "{U}{U}",
        &["Merfolk"],
        2,
        2,
    )
    .with_ability(Ability::anthem(merfolk(), 1, 1))
    .with_ability(Ability::grant(merfolk(), Keyword::Islandwalk))
}
