use crate::helpers::*;
use crate::ids::LEONIN_VANGUARD;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::turn::Step;

// Leonin Vanguard: At the beginning of combat on your turn, if you control three or more creatures, this creature gets +1/+1 until end of turn and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEONIN_VANGUARD,
        "Leonin Vanguard",
        "{W}",
        &["Cat", "Soldier"],
        1,
        1,
    )
    .with_ability(Ability::triggered_if(
        Trigger::step_begins(Step::BeginningOfCombat, Who::You),
        Condition::AmountAtLeast {
            amount: Amount::Aggregate {
                over: Objects::Matching(creatures_you_control()),
                what: Aggregate::Count,
            },
            n: 3,
        },
        vec![],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
            Effect::gain_life(1),
        ]),
    ).with_text("At the beginning of combat on your turn, if you control three or more creatures, this creature gets +1/+1 until end of turn and you gain 1 life."))
}
