use crate::helpers::*;
use crate::ids::DESCENDANT_OF_MASUMARO;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Descendant of Masumaro: At the beginning of your upkeep, put a +1/+1 counter on this creature for each card in your hand, then remove a +1/+1 counter from this creature for each card in target opponent's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DESCENDANT_OF_MASUMARO, "Descendant of Masumaro", "{2}{G}", &["Human", "Monk"], 1, 1)
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![TargetSpec::opponent()], Effect::seq(vec![
    Effect::PutCounters { on: Objects::This, counter: CounterKind::PlusOnePlusOne, count: cards_in_your_hand() },
    Effect::RemoveCounters { from: Objects::This, counter: CounterKind::PlusOnePlusOne, count: count(ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0))) },
])).with_text("At the beginning of your upkeep, put a +1/+1 counter on this creature for each card in your hand, then remove a +1/+1 counter from this creature for each card in target opponent's hand."))
}
