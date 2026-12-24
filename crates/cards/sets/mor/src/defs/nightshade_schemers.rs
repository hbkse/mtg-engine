use crate::helpers::*;
use crate::ids::NIGHTSHADE_SCHEMERS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Nightshade Schemers: Flying
// Kinship — At the beginning of your upkeep, you may look at the top card of your library. If it shares a creature type with this creature, you may reveal it. If you do, each opponent loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIGHTSHADE_SCHEMERS,
        "Nightshade Schemers",
        "{4}{B}",
        &["Faerie", "Wizard"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(kinship(
        lose(2, PlayerRef::EachOpponent),
        "Kinship — At the beginning of your upkeep, you may look at the top card of your library. If it shares a creature type with this creature, you may reveal it. If you do, each opponent loses 2 life.",
    ))
}
