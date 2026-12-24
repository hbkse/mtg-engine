use crate::helpers::*;
use crate::ids::SURRAK_THE_HUNT_CALLER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Surrak, the Hunt Caller: Formidable — At the beginning of combat on your turn, if creatures you control have total power 8 or greater, target creature you control gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SURRAK_THE_HUNT_CALLER,
        "Surrak, the Hunt Caller",
        "{2}{G}{G}",
        &["Human", "Warrior"],
        5,
        4,
    )
    .legendary()
    .with_ability(Ability::triggered_if(
        Trigger::step_begins(Step::BeginningOfCombat, Who::You),
        Condition::AmountAtLeast {
            amount: Amount::Aggregate {
                over: Objects::Matching(creatures_you_control()),
                what: Aggregate::TotalPower,
            },
            n: 8,
        },
        vec![TargetSpec::creature().you_control()],
        Effect::gain_keyword(Objects::Target(0), Haste),
    ).with_text("Formidable — At the beginning of combat on your turn, if creatures you control have total power 8 or greater, target creature you control gains haste until end of turn. (It can attack and {T} no matter when it came under your control.)"))
}
