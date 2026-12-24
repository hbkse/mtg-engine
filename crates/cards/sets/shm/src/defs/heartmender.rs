use crate::helpers::*;
use crate::ids::HEARTMENDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;

// Heartmender: At the beginning of your upkeep, remove a -1/-1 counter from each creature you control.
// Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEARTMENDER,
        "Heartmender",
        "{2}{G/W}{G/W}",
        &["Elemental"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::RemoveCounters {
                from: Objects::Matching(creatures_you_control()),
                counter: CounterKind::MinusOneMinusOne,
                count: Amount::Fixed(1),
            },
        )
        .with_text("At the beginning of your upkeep, remove a -1/-1 counter from each creature you control."),
    )
    .with_ability(Ability::persist())
}
