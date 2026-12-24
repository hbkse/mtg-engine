use crate::helpers::*;
use crate::ids::EPF_POINT_SQUAD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// EPF Point Squad: Alliance — Whenever another creature you control enters, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EPF_POINT_SQUAD,
        "EPF Point Squad",
        "{1}{R/W}{R/W}",
        &["Human", "Soldier"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            another_creature_enters(),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Alliance — Whenever another creature you control enters, put a +1/+1 counter on this creature."),
    )
}
