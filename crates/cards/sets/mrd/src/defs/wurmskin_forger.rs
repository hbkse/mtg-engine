use crate::ids::WURMSKIN_FORGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Wurmskin Forger: When this creature enters, distribute three +1/+1 counters among one, two, or three target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WURMSKIN_FORGER, "Wurmskin Forger", "{5}{G}{G}", &["Elf", "Warrior"], 2, 2)
.with_ability(Ability::triggered(Trigger::this_enters(), vec![TargetSpec::creature().divided(3)], Effect::PutCounters { on: Objects::EachTarget, counter: CounterKind::PlusOnePlusOne, count: Amount::Listings }).with_text("When this creature enters, distribute three +1/+1 counters among one, two, or three target creatures."))
}
