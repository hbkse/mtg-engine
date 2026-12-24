use crate::ids::ARABA_MOTHRIDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Araba Mothrider: Flying
// Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARABA_MOTHRIDER,
        "Araba Mothrider",
        "{1}{W}",
        &["Human", "Samurai"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::bushido(1))
}
