use crate::helpers::*;
use crate::ids::CHRISTINE_CHAPEL_COMBAT_MEDIC;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Christine Chapel, Combat Medic: Strange new worlds — When Christine Chapel enters, you gain life equal to the number of differently named lands you control.
// Whenever you gain life, put two +1/+1 counters on Christine Chapel.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHRISTINE_CHAPEL_COMBAT_MEDIC, "Christine Chapel, Combat Medic", "{3}{G}", &["Human", "Doctor"], 2, 2)
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Aggregate {
                over: Objects::Matching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
                what: Aggregate::DistinctNames,
            },
        })
        .with_text("Strange new worlds — When Christine Chapel enters, you gain life equal to the number of differently named lands you control."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            plus_one(Objects::This, 2),
        )
        .with_text("Whenever you gain life, put two +1/+1 counters on Christine Chapel."),
    )
}
