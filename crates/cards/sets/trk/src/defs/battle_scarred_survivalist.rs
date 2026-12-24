use crate::ids::BATTLE_SCARRED_SURVIVALIST;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Battle-Scarred Survivalist: Menace (This creature can't be blocked except by two or more creatures.)
// Whenever another creature dies, put a +1/+1 counter on this creature. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BATTLE_SCARRED_SURVIVALIST,
        "Battle-Scarred Survivalist",
        "{1}{B}",
        &["Klingon", "Scout"],
        1,
        1,
    )
    .with_keywords(&[Menace])
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().other()),
            vec![],
            mtg_engine_core::effect::Effect::plus_one_counters_on_self(1),
        )
        .triggers_only_once_each_turn()
        .with_text("Whenever another creature dies, put a +1/+1 counter on this creature. This ability triggers only once each turn."),
    )
}
