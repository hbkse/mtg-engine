use crate::ids::SAMURAI_ENFORCERS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Samurai Enforcers: Bushido 2 (Whenever this creature blocks or becomes blocked, it gets +2/+2 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAMURAI_ENFORCERS,
        "Samurai Enforcers",
        "{4}{W}{W}",
        &["Human", "Samurai"],
        4,
        4,
    )
    .with_ability(Ability::bushido(2))
}
