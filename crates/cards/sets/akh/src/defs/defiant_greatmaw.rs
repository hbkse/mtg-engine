use crate::helpers::*;
use crate::ids::DEFIANT_GREATMAW;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Defiant Greatmaw: When this creature enters, put two -1/-1 counters on target creature you control.
// Whenever you put one or more -1/-1 counters on this creature, remove a -1/-1 counter from another target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DEFIANT_GREATMAW, "Defiant Greatmaw", "{2}{G}", &["Hippo"], 4, 5).with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creatures_you_control())],
            put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 2),
        )
        .with_text("When this creature enters, put two -1/-1 counters on target creature you control."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::counters_put(ObjectFilter::attached_self(), CounterKind::MinusOneMinusOne, Who::You),
            vec![TargetSpec::object(creatures_you_control().other())],
            Effect::RemoveCounters {
                from: Objects::Target(0),
                counter: CounterKind::MinusOneMinusOne,
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever you put one or more -1/-1 counters on this creature, remove a -1/-1 counter from another target creature you control."),
    )
}
