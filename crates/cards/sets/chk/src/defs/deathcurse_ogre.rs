use crate::helpers::*;
use crate::ids::DEATHCURSE_OGRE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;

// Deathcurse Ogre: When this creature dies, each player loses 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEATHCURSE_OGRE,
        "Deathcurse Ogre",
        "{5}{B}",
        &["Ogre", "Warrior"],
        3,
        3,
    )
    .with_ability(
        Ability::when_dies(Effect::ForEachPlayer {
            players: PlayerRef::EachPlayer,
            effect: Box::new(lose(3, PlayerRef::ThatPlayer)),
        })
        .with_text("When this creature dies, each player loses 3 life."),
    )
}
