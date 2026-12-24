use crate::ids::COUNCIL_OF_THE_ABSOLUTE;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Council of the Absolute: As this creature enters, choose a noncreature, nonland card name.
// Your opponents can't cast spells with the chosen name.
// Spells with the chosen name you cast cost {2} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COUNCIL_OF_THE_ABSOLUTE,
        "Council of the Absolute",
        "{2}{W}{U}",
        &["Human", "Advisor"],
        2,
        4,
    )
    .with_ability(Ability::as_enters_choose(
        EnterChoiceKind::NoncreatureNonlandCardName,
    ))
    .with_ability(Ability::Static(StaticAbility::CantCast {
        spells: ObjectFilter::spell().chosen_name(),
        casters: Who::Opponent,
    }))
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().chosen_name(),
        amount: 2,
        per: None,
    }))
}
