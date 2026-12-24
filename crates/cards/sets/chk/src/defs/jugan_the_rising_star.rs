use crate::ids::JUGAN_THE_RISING_STAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Jugan, the Rising Star: Flying
// When Jugan dies, you may distribute five +1/+1 counters among any number of target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(JUGAN_THE_RISING_STAR, "Jugan, the Rising Star", "{3}{G}{G}{G}", &["Dragon", "Spirit"], 5, 5)
.legendary()
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::triggered(Trigger::this_dies(), vec![TargetSpec::creature().any_number().divided(5)], Effect::Optional { effect: Box::new(Effect::PutCounters { on: Objects::EachTarget, counter: CounterKind::PlusOnePlusOne, count: Amount::Listings }) }).with_text("When Jugan dies, you may distribute five +1/+1 counters among any number of target creatures."))
}
