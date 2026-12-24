use crate::helpers::*;
use crate::ids::HORNBASH_MENTOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Hornbash Mentor: When this creature enters, put a trample counter on target non-Human creature you control.
// {2}{G}, {T}: Put a +1/+1 counter on each creature you control with trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HORNBASH_MENTOR, "Hornbash Mentor", "{2}{G}", &["Human", "Warrior"], 3, 3)
    .with_ability(Ability::triggered(
        Trigger::this_enters(),
        vec![TargetSpec::object(creatures_you_control().not_subtype("Human"))],
        put_counters(Objects::Target(0), named("trample"), 1),
    )
    .with_text("When this creature enters, put a trample counter on target non-Human creature you control."))
    .with_ability(Ability::activated(
        vec![mana("{2}{G}"), Cost::Tap],
        vec![],
        Effect::PutCounters { on: Objects::Matching(creatures_you_control().with_keyword(Keyword::Trample)), counter: CounterKind::PlusOnePlusOne, count: Amount::Fixed(1) },
    )
    .with_text("{2}{G}, {T}: Put a +1/+1 counter on each creature you control with trample."))
}
