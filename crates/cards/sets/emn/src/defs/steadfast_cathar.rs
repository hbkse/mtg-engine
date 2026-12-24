use crate::ids::STEADFAST_CATHAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Steadfast Cathar: Whenever this creature attacks, it gets +0/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STEADFAST_CATHAR,
        "Steadfast Cathar",
        "{1}{W}",
        &["Human", "Soldier"],
        2,
        1,
    )
    .with_ability(
        Ability::when_attacks(Effect::pump_self(0, 2))
            .with_text("Whenever this creature attacks, it gets +0/+2 until end of turn."),
    )
}
