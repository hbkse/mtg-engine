use crate::helpers::*;
use crate::ids::DAWNSTRIKE_VANGUARD;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Dawnstrike Vanguard: Lifelink
// At the beginning of your end step, if you control two or more tapped creatures, put a +1/+1 counter on each creature you control other than this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAWNSTRIKE_VANGUARD,
        "Dawnstrike Vanguard",
        "{5}{W}",
        &["Human", "Knight"],
        4,
        5,
    )
    .with_keywords(&[Lifelink])
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            control_at_least(ObjectFilter::creature().tapped(true), 2),
            vec![],
            plus_one_counter_on(Objects::Matching(creatures_you_control().other())),
        )
        .with_text("At the beginning of your end step, if you control two or more tapped creatures, put a +1/+1 counter on each creature you control other than this creature."),
    )
}
