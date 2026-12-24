use crate::helpers::*;
use crate::ids::KEENSIGHT_MENTOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Keensight Mentor: When this creature enters, put a vigilance counter on target non-Human creature you control.
// {1}{W}, {T}: Put a +1/+1 counter on each creature you control with vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KEENSIGHT_MENTOR, "Keensight Mentor", "{2}{W}", &["Human", "Cleric"], 1, 4)
    .with_ability(Ability::triggered(
        Trigger::this_enters(),
        vec![TargetSpec::object(creatures_you_control().not_subtype("Human"))],
        put_counters(Objects::Target(0), named("vigilance"), 1),
    )
    .with_text("When this creature enters, put a vigilance counter on target non-Human creature you control."))
    .with_ability(Ability::activated(
        vec![mana("{1}{W}"), Cost::Tap],
        vec![],
        Effect::PutCounters { on: Objects::Matching(creatures_you_control().with_keyword(Keyword::Vigilance)), counter: CounterKind::PlusOnePlusOne, count: Amount::Fixed(1) },
    )
    .with_text("{1}{W}, {T}: Put a +1/+1 counter on each creature you control with vigilance."))
}
