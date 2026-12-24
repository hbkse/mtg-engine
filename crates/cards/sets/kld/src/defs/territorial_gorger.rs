use crate::ids::TERRITORIAL_GORGER;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;

// Territorial Gorger: Trample
// Whenever you get one or more {E} (energy counters), this creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TERRITORIAL_GORGER, "Territorial Gorger", "{3}{R}", &["Gremlin"], 2, 2)
        .with_keywords(&[Trample])
        // Rules 122.6 / 603.2c: once per instruction, however many.
        .with_ability(
            Ability::triggered(
                Trigger::gets_counters(Who::You, CounterKind::energy()),
                vec![],
                Effect::pump_self(2, 2),
            )
            .with_text("Whenever you get one or more {E} (energy counters), this creature gets +2/+2 until end of turn."),
        )
}
