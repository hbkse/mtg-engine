use crate::helpers::*;
use crate::ids::SANCTUM_PRELATE;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};

// Sanctum Prelate: As this creature enters, choose a number.
// Noncreature spells with mana value equal to the chosen number can't be cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SANCTUM_PRELATE,
        "Sanctum Prelate",
        "{1}{W}{W}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::Number {
        min: 0,
        max: None,
    }))
    .with_ability(Ability::as_long_as(
        // Rule 607.5a: with no number chosen, it stops nothing.
        Condition::NumberChosen,
        // Rule 601.3a: judged with the X chosen.
        StaticAbility::CantCast {
            spells: noncreature_spell().mana_value_amount(Amount::ChosenNumber),
            casters: Who::Any,
        },
    ))
}
