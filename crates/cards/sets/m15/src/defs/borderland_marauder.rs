use crate::ids::BORDERLAND_MARAUDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Borderland Marauder: Whenever this creature attacks, it gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BORDERLAND_MARAUDER,
        "Borderland Marauder",
        "{1}{R}",
        &["Human", "Warrior"],
        1,
        2,
    )
    .with_ability(
        Ability::when_attacks(Effect::pump_self(2, 0))
            .with_text("Whenever this creature attacks, it gets +2/+0 until end of turn."),
    )
}
