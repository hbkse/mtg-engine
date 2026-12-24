use crate::helpers::*;
use crate::ids::DUSKFANG_MENTOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Duskfang Mentor: When this creature enters, put a lifelink counter on target non-Human creature you control.
// {1}{B}, {T}: Put a +1/+1 counter on each creature you control with lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DUSKFANG_MENTOR, "Duskfang Mentor", "{2}{B}", &["Human", "Cleric"], 1, 3)
    .with_ability(Ability::triggered(
        Trigger::this_enters(),
        vec![TargetSpec::object(creatures_you_control().not_subtype("Human"))],
        put_counters(Objects::Target(0), named("lifelink"), 1),
    )
    .with_text("When this creature enters, put a lifelink counter on target non-Human creature you control."))
    .with_ability(Ability::activated(
        vec![mana("{1}{B}"), Cost::Tap],
        vec![],
        Effect::PutCounters { on: Objects::Matching(creatures_you_control().with_keyword(Keyword::Lifelink)), counter: CounterKind::PlusOnePlusOne, count: Amount::Fixed(1) },
    )
    .with_text("{1}{B}, {T}: Put a +1/+1 counter on each creature you control with lifelink."))
}
