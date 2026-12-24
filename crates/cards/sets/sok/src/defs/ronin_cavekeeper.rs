use crate::ids::RONIN_CAVEKEEPER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Ronin Cavekeeper: Bushido 2 (Whenever this creature blocks or becomes blocked, it gets +2/+2 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RONIN_CAVEKEEPER,
        "Ronin Cavekeeper",
        "{5}{R}",
        &["Human", "Samurai"],
        4,
        3,
    )
    .with_ability(Ability::bushido(2))
}
