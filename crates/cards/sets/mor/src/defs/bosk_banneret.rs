use crate::ids::BOSK_BANNERET;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Bosk Banneret: Treefolk spells and Shaman spells you cast cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOSK_BANNERET,
        "Bosk Banneret",
        "{1}{G}",
        &["Treefolk", "Shaman"],
        1,
        3,
    )
    // One list: a spell that's both costs {1} less, not {2}.
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().subtype("Treefolk").subtype("Shaman"),
        amount: 1,
        per: None,
    }))
}
