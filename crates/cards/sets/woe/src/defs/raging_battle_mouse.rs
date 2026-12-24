use crate::helpers::*;
use crate::ids::RAGING_BATTLE_MOUSE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Raging Battle Mouse: The second spell you cast each turn costs {1} less to cast.
// Celebration — At the beginning of combat on your turn, if two or more nonland permanents entered the battlefield under your control this turn, target creature you control gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAGING_BATTLE_MOUSE,
        "Raging Battle Mouse",
        "{1}{R}",
        &["Mouse"],
        2,
        1,
    )
    // Rule 118.7a.
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().nth_spell_this_turn(2),
        amount: 1,
        per: None,
    }))
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            celebration(),
            vec![TargetSpec::object(creatures_you_control())],
            Effect::pump(0, 1, 1),
        )
        .with_text("Celebration — At the beginning of combat on your turn, if two or more nonland permanents entered the battlefield under your control this turn, target creature you control gets +1/+1 until end of turn."),
    )
}
