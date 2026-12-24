use crate::ids::VILLAGE_CANNIBALS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Village Cannibals: Whenever another Human creature dies, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VILLAGE_CANNIBALS,
        "Village Cannibals",
        "{2}{B}",
        &["Human"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().subtype("Human").other()),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever another Human creature dies, put a +1/+1 counter on this creature."),
    )
}
