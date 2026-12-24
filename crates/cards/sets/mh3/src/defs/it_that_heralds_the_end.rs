use crate::helpers::*;
use crate::ids::IT_THAT_HERALDS_THE_END;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// It That Heralds the End: Colorless spells you cast with mana value 7 or greater cost {1} less to cast.
// Other colorless creatures you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IT_THAT_HERALDS_THE_END,
        "It That Heralds the End",
        "{1}{C}",
        &["Eldrazi", "Drone"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().colorless().min_mana_value(7),
        amount: 1,
        per: None,
    }))
    .with_ability(Ability::anthem(
        creatures_you_control().colorless().other(),
        1,
        1,
    ))
}
