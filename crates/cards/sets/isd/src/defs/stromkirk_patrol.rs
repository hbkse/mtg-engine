use crate::ids::STROMKIRK_PATROL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Stromkirk Patrol: Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STROMKIRK_PATROL,
        "Stromkirk Patrol",
        "{4}{B}",
        &["Vampire", "Soldier"],
        4,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text(
            "Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.",
        ),
    )
}
