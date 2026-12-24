use crate::helpers::*;
use crate::ids::FRILLSCARE_MENTOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Frillscare Mentor: When this creature enters, put a menace counter on target non-Human creature you control.
// {2}{R}, {T}: Put a +1/+1 counter on each creature you control with menace.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FRILLSCARE_MENTOR, "Frillscare Mentor", "{2}{R}", &["Human", "Warrior"], 3, 2)
    .with_ability(Ability::triggered(
        Trigger::this_enters(),
        vec![TargetSpec::object(creatures_you_control().not_subtype("Human"))],
        put_counters(Objects::Target(0), named("menace"), 1),
    )
    .with_text("When this creature enters, put a menace counter on target non-Human creature you control."))
    .with_ability(Ability::activated(
        vec![mana("{2}{R}"), Cost::Tap],
        vec![],
        Effect::PutCounters { on: Objects::Matching(creatures_you_control().with_keyword(Keyword::Menace)), counter: CounterKind::PlusOnePlusOne, count: Amount::Fixed(1) },
    )
    .with_text("{2}{R}, {T}: Put a +1/+1 counter on each creature you control with menace."))
}
