use crate::helpers::*;
use crate::ids::WANDERING_GRAYBEARD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Wandering Graybeard: Kinship — At the beginning of your upkeep, you may look at the top card of your library. If it shares a creature type with this creature, you may reveal it. If you do, you gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WANDERING_GRAYBEARD,
        "Wandering Graybeard",
        "{3}{W}{W}",
        &["Giant", "Wizard"],
        4,
        4,
    )
    .with_ability(kinship(
        Effect::gain_life(4),
        "Kinship — At the beginning of your upkeep, you may look at the top card of your library. If it shares a creature type with this creature, you may reveal it. If you do, you gain 4 life.",
    ))
}
