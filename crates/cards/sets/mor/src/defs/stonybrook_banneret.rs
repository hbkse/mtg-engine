use crate::ids::STONYBROOK_BANNERET;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Stonybrook Banneret: Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
// Merfolk spells and Wizard spells you cast cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STONYBROOK_BANNERET,
        "Stonybrook Banneret",
        "{1}{U}",
        &["Merfolk", "Wizard"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Islandwalk])
    // One list: a spell that's both costs {1} less, not {2}.
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().subtype("Merfolk").subtype("Wizard"),
        amount: 1,
        per: None,
    }))
}
