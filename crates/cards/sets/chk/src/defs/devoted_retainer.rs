use crate::ids::DEVOTED_RETAINER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Devoted Retainer: Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEVOTED_RETAINER,
        "Devoted Retainer",
        "{W}",
        &["Human", "Samurai"],
        1,
        1,
    )
    .with_ability(Ability::bushido(1))
}
