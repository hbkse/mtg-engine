use crate::ids::ARCBOUND_FIEND;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Arcbound Fiend: Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
// At the beginning of your upkeep, you may move a +1/+1 counter from target creature onto this creature.
// Modular 3 (This creature enters with three +1/+1 counters on it. When it dies, you may put its +1/+1 counters on target artifact creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARCBOUND_FIEND, "Arcbound Fiend", "{6}", &["Horror"], 0, 0)
.also_type(CardType::Artifact)
.with_keywords(&[Keyword::Fear])
.modular(3)
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![TargetSpec::creature()], Effect::Optional { effect: Box::new(Effect::MoveCounters { from: Objects::Target(0), to: Objects::This, counter: Some(CounterKind::PlusOnePlusOne), count: Some(Amount::Fixed(1)) }) }).with_text("At the beginning of your upkeep, you may move a +1/+1 counter from target creature onto this creature."))
}
