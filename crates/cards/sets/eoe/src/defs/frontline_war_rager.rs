use crate::helpers::*;
use crate::ids::FRONTLINE_WAR_RAGER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Frontline War-Rager: At the beginning of your end step, if you control two or more tapped creatures, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FRONTLINE_WAR_RAGER,
        "Frontline War-Rager",
        "{2}{R}",
        &["Kavu", "Soldier"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            control_at_least(ObjectFilter::creature().tapped(true), 2),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("At the beginning of your end step, if you control two or more tapped creatures, put a +1/+1 counter on this creature."),
    )
}
