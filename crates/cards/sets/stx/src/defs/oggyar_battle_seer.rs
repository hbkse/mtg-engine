use crate::ids::OGGYAR_BATTLE_SEER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Oggyar Battle-Seer: Haste
// {T}: Scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OGGYAR_BATTLE_SEER,
        "Oggyar Battle-Seer",
        "{3}{U}{R}",
        &["Ogre", "Shaman"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::activated(vec![Cost::Tap], vec![], Effect::scry(1)).with_text("{T}: Scry 1."),
    )
}
