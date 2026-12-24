use crate::ids::PURPLE_WORM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;

// Purple Worm: This spell costs {2} less to cast if a creature died this turn.
// Ward {2}
pub fn card() -> CardDefinition {
    CardDefinition::creature(PURPLE_WORM, "Purple Worm", "{5}{G}{G}", &["Worm"], 8, 7)
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(Condition::creature_died_this_turn()),
        })
        .with_ability(Ability::ward("{2}", 0))
}
