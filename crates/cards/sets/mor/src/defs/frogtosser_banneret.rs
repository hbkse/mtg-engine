use crate::ids::FROGTOSSER_BANNERET;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Frogtosser Banneret: Haste
// Goblin spells and Rogue spells you cast cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FROGTOSSER_BANNERET,
        "Frogtosser Banneret",
        "{1}{B}",
        &["Goblin", "Rogue"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Haste])
    // One list: a spell that's both costs {1} less, not {2}.
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().subtype("Goblin").subtype("Rogue"),
        amount: 1,
        per: None,
    }))
}
