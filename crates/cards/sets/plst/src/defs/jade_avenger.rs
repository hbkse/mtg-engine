use crate::ids::JADE_AVENGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Jade Avenger: Bushido 2 (Whenever this creature blocks or becomes blocked, it gets +2/+2 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JADE_AVENGER,
        "Jade Avenger",
        "{1}{G}",
        &["Frog", "Samurai"],
        2,
        2,
    )
    .with_ability(Ability::bushido(2))
}
