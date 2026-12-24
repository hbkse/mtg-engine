use crate::helpers::*;
use crate::ids::BROKERS_ASCENDANCY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Brokers Ascendancy: At the beginning of your end step, put a +1/+1 counter on each creature you control and a loyalty counter on each planeswalker you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BROKERS_ASCENDANCY, "Brokers Ascendancy", "{G}{W}{U}").with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::seq(vec![
                plus_one_counter_on(Objects::Matching(creatures_you_control())),
                put_counters(
                    Objects::Matching(planeswalkers_you_control()),
                    CounterKind::Loyalty,
                    1,
                ),
            ]),
        )
        .with_text("At the beginning of your end step, put a +1/+1 counter on each creature you control and a loyalty counter on each planeswalker you control."),
    )
}
