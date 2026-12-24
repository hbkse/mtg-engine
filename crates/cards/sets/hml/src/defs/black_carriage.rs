use crate::helpers::ice_age::{doesnt_untap, only_if};
use crate::helpers::*;
use crate::ids::BLACK_CARRIAGE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Black Carriage: Trample
// This creature doesn't untap during your untap step.
// Sacrifice a creature: Untap this creature. Activate only during your upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLACK_CARRIAGE,
        "Black Carriage",
        "{3}{B}{B}",
        &["Horse"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(doesnt_untap(ObjectFilter::attached_self()))
    .with_ability(
        only_if(
            Ability::activated(
                vec![Cost::SacrificeMatching(creatures_you_control())],
                vec![],
                Effect::Untap(Objects::This),
            ),
            Condition::All(vec![
                Condition::YourTurn,
                Condition::DuringStep(Step::Upkeep),
            ]),
        )
        .with_text("Sacrifice a creature: Untap this creature. Activate only during your upkeep."),
    )
}
