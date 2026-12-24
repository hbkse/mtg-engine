use crate::ids::LORD_OF_ATLANTIS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Lord of Atlantis: Other Merfolk get +1/+1 and have islandwalk. (They can't be blocked as long as defending player controls an Island.)
pub fn card() -> CardDefinition {
    // Every player's Merfolk, not only yours.
    let merfolk = || ObjectFilter::permanent().subtype("Merfolk").other();
    CardDefinition::creature(
        LORD_OF_ATLANTIS,
        "Lord of Atlantis",
        "{U}{U}",
        &["Merfolk"],
        2,
        2,
    )
    .with_ability(Ability::anthem(merfolk(), 1, 1))
    .with_ability(Ability::grant(merfolk(), Keyword::Islandwalk))
}
