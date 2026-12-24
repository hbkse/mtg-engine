use crate::helpers::*;
use crate::ids::STROMKIRK_BLOODTHIEF;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Stromkirk Bloodthief: At the beginning of your end step, if an opponent lost life this turn, put a +1/+1 counter on target Vampire you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STROMKIRK_BLOODTHIEF,
        "Stromkirk Bloodthief",
        "{2}{B}",
        &["Vampire", "Rogue"],
        2,
        2,
    )
    .with_ability(Ability::triggered_if(
        Trigger::your_end_step(),
        Condition::opponent_lost_life_this_turn(),
        vec![TargetSpec::object(
            ObjectFilter::permanent().subtype("Vampire").you_control(),
        )],
        plus_counter(0),
    ).with_text("At the beginning of your end step, if an opponent lost life this turn, put a +1/+1 counter on target Vampire you control."))
}
