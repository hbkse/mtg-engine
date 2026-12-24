use crate::helpers::*;
use crate::ids::WATERSPOUT_WEAVERS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Waterspout Weavers: Kinship — At the beginning of your upkeep, you may look at the top card of your library. If it shares a creature type with this creature, you may reveal it. If you do, each creature you control gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WATERSPOUT_WEAVERS,
        "Waterspout Weavers",
        "{3}{U}{U}",
        &["Merfolk", "Wizard"],
        3,
        3,
    )
    .with_ability(kinship(
        Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Flying),
        "Kinship — At the beginning of your upkeep, you may look at the top card of your library. If it shares a creature type with this creature, you may reveal it. If you do, each creature you control gains flying until end of turn.",
    ))
}
