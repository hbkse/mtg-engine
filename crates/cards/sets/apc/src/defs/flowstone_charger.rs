use crate::ids::FLOWSTONE_CHARGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Flowstone Charger: Whenever this creature attacks, it gets +3/-3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLOWSTONE_CHARGER,
        "Flowstone Charger",
        "{2}{R}{W}",
        &["Beast"],
        2,
        5,
    )
    .with_ability(
        Ability::when_attacks(Effect::pump_self(3, -3))
            .with_text("Whenever this creature attacks, it gets +3/-3 until end of turn."),
    )
}
