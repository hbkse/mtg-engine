use crate::helpers::*;
use crate::ids::VISIONS_OF_DOMINANCE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::action::AlternativeCost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Visions of Dominance: Put a +1/+1 counter on target creature, then double the number of +1/+1 counters on it.
// Flashback {8}{G}{G}. This spell costs {X} less to cast this way, where X is the greatest mana value of a commander you own on the battlefield or in the command zone. (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VISIONS_OF_DOMINANCE, "Visions of Dominance", "{2}{G}")
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                plus_counter(0),
                Effect::DoubleCounters {
                    on: Objects::Target(0),
                    counter: Some(CounterKind::PlusOnePlusOne),
                },
            ]),
        )
        // Rules 601.2f / 118.7a.
        .with_ability(Ability::flashback("{8}{G}{G}"))
        .with_ability(Ability::CostsLessBy(Amount::IfElse {
            condition: Box::new(Condition::AlternativeCostPaid(AlternativeCost::Flashback)),
            then: Box::new(Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::commander_in_play_or_command_zone(
                    ControllerFilter::You,
                )),
                what: Aggregate::GreatestManaValue,
            }),
            otherwise: Box::new(Amount::Fixed(0)),
        }))
}
