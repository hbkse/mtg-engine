use crate::ids::BALLYRUSH_BANNERET;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Ballyrush Banneret: Kithkin spells and Soldier spells you cast cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BALLYRUSH_BANNERET,
        "Ballyrush Banneret",
        "{1}{W}",
        &["Kithkin", "Soldier"],
        2,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().any_of(vec![
            ObjectFilter::spell().subtype("Kithkin"),
            ObjectFilter::spell().subtype("Soldier"),
        ]),
        amount: 1,
        per: None,
    }))
}
