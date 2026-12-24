use crate::ids::KONDA_LORD_OF_EIGANJO;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Konda, Lord of Eiganjo: Vigilance, indestructible
// Bushido 5 (Whenever this creature blocks or becomes blocked, it gets +5/+5 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KONDA_LORD_OF_EIGANJO,
        "Konda, Lord of Eiganjo",
        "{5}{W}{W}",
        &["Human", "Samurai"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance, Keyword::Indestructible])
    .with_ability(Ability::bushido(5))
}
