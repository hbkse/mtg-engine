use crate::helpers::*;
use crate::ids::WINGSPAN_MENTOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Wingspan Mentor: When this creature enters, put a flying counter on target non-Human creature you control.
// {2}{U}, {T}: Put a +1/+1 counter on each creature you control with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WINGSPAN_MENTOR, "Wingspan Mentor", "{2}{U}", &["Human", "Wizard"], 1, 3)
    .with_ability(Ability::triggered(
        Trigger::this_enters(),
        vec![TargetSpec::object(creatures_you_control().not_subtype("Human"))],
        put_counters(Objects::Target(0), named("flying"), 1),
    )
    .with_text("When this creature enters, put a flying counter on target non-Human creature you control."))
    .with_ability(Ability::activated(
        vec![mana("{2}{U}"), Cost::Tap],
        vec![],
        Effect::PutCounters { on: Objects::Matching(creatures_you_control().with_keyword(Keyword::Flying)), counter: CounterKind::PlusOnePlusOne, count: Amount::Fixed(1) },
    )
    .with_text("{2}{U}, {T}: Put a +1/+1 counter on each creature you control with flying."))
}
