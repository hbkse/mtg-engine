use crate::helpers::*;
use crate::ids::SOULCAGE_FIEND;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Soulcage Fiend: When this creature dies, each player loses 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOULCAGE_FIEND,
        "Soulcage Fiend",
        "{1}{B}{B}",
        &["Demon"],
        3,
        2,
    )
    .with_ability(
        Ability::when_dies(Effect::ForEachPlayer {
            players: PlayerRef::EachPlayer,
            effect: Box::new(lose(3, PlayerRef::ThatPlayer)),
        })
        .with_text("When this creature dies, each player loses 3 life."),
    )
}
