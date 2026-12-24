use crate::ids::HOLLOW_DOGS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Hollow Dogs: Whenever this creature attacks, it gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOLLOW_DOGS,
        "Hollow Dogs",
        "{4}{B}",
        &["Phyrexian", "Zombie", "Dog"],
        3,
        3,
    )
    .with_ability(
        Ability::when_attacks(Effect::pump_self(2, 0))
            .with_text("Whenever this creature attacks, it gets +2/+0 until end of turn."),
    )
}
