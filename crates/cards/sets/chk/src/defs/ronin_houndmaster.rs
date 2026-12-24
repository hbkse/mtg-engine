use crate::ids::RONIN_HOUNDMASTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Ronin Houndmaster: Haste
// Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RONIN_HOUNDMASTER,
        "Ronin Houndmaster",
        "{2}{R}",
        &["Human", "Samurai"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::bushido(1))
}
