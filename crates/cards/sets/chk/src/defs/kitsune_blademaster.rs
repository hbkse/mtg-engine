use crate::ids::KITSUNE_BLADEMASTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Kitsune Blademaster: First strike
// Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KITSUNE_BLADEMASTER,
        "Kitsune Blademaster",
        "{2}{W}",
        &["Fox", "Samurai"],
        2,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(Ability::bushido(1))
}
