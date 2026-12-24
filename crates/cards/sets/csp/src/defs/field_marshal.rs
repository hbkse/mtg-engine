use crate::ids::FIELD_MARSHAL;
use mtg_engine_core::ability::{Ability, Keyword::FirstStrike};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Field Marshal: Other Soldier creatures get +1/+1 and have first strike. (They deal combat damage before creatures without first strike.)
pub fn card() -> CardDefinition {
    let other_soldiers = || ObjectFilter::creature().subtype("Soldier").other();
    CardDefinition::creature(
        FIELD_MARSHAL,
        "Field Marshal",
        "{1}{W}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(Ability::anthem(other_soldiers(), 1, 1))
    .with_ability(Ability::grant(other_soldiers(), FirstStrike))
}
