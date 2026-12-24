use crate::helpers::*;
use crate::ids::TRELASARRA_MOON_DANCER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Trelasarra, Moon Dancer: Whenever you gain life, put a +1/+1 counter on Trelasarra and scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRELASARRA_MOON_DANCER,
        "Trelasarra, Moon Dancer",
        "{G}{W}",
        &["Elf", "Cleric"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            Effect::seq(vec![plus_one_counter_on(Objects::This), Effect::scry(1)]),
        )
        .with_text("Whenever you gain life, put a +1/+1 counter on Trelasarra and scry 1."),
    )
}
