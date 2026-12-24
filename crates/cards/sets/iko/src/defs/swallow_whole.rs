use crate::helpers::*;
use crate::ids::SWALLOW_WHOLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Swallow Whole: As an additional cost to cast this spell, tap an untapped creature you control.
// Exile target tapped creature. Put a +1/+1 counter on the creature tapped to pay this spell's additional cost.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SWALLOW_WHOLE, "Swallow Whole", "{W}")
        .with_ability(Ability::AdditionalCost(Cost::tap_matching(
            creatures_you_control(),
            1,
        )))
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().tapped(true))],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                Effect::PutCounters {
                    on: Objects::PaidForCost,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                },
            ]),
        )
}
