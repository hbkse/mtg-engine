use crate::ids::CHARGING_GRIFFIN;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Charging Griffin: Flying (This creature can't be blocked except by creatures with flying or reach.)
// Whenever this creature attacks, it gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHARGING_GRIFFIN,
        "Charging Griffin",
        "{3}{W}",
        &["Griffin"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_attacks(Effect::pump_self(1, 1))
            .with_text("Whenever this creature attacks, it gets +1/+1 until end of turn."),
    )
}
