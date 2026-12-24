use crate::ids::SKY_SCOURER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Sky Scourer: Devoid (This card has no color.)
// Flying
// Whenever you cast a colorless spell, this creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKY_SCOURER,
        "Sky Scourer",
        "{1}{B}",
        &["Eldrazi", "Drone"],
        1,
        2,
    )
    .devoid()
    .with_keywords(&[Keyword::Flying])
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
