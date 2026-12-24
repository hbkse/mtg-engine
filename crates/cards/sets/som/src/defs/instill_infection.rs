use crate::helpers::*;
use crate::ids::INSTILL_INFECTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Instill Infection: Put a -1/-1 counter on target creature.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INSTILL_INFECTION, "Instill Infection", "{3}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 1),
            Effect::draw(1),
        ]),
    )
}
