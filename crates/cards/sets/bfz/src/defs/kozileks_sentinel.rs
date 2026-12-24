use crate::ids::KOZILEKS_SENTINEL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Kozilek's Sentinel: Devoid (This card has no color.)
// Whenever you cast a colorless spell, this creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOZILEKS_SENTINEL,
        "Kozilek's Sentinel",
        "{1}{R}",
        &["Eldrazi", "Drone"],
        1,
        4,
    )
    .devoid()
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().colorless()),
            vec![],
            Effect::pump_self(1, 0),
        )
        .with_text(
            "Whenever you cast a colorless spell, this creature gets +1/+0 until end of turn.",
        ),
    )
}
