use crate::ids::MOTHRIDER_SAMURAI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Mothrider Samurai: Flying
// Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOTHRIDER_SAMURAI,
        "Mothrider Samurai",
        "{3}{W}",
        &["Human", "Samurai"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::bushido(1))
}
