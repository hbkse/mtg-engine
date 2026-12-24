use crate::helpers::*;
use crate::ids::SQUEAKING_PIE_GRUBFELLOWS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Squeaking Pie Grubfellows: Kinship — At the beginning of your upkeep, you may look at the top card of your library. If it shares a creature type with this creature, you may reveal it. If you do, each opponent discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SQUEAKING_PIE_GRUBFELLOWS,
        "Squeaking Pie Grubfellows",
        "{3}{B}",
        &["Goblin", "Shaman"],
        3,
        2,
    )
    .with_ability(kinship(
        discard_for(1, PlayerRef::EachOpponent),
        "Kinship — At the beginning of your upkeep, you may look at the top card of your library. If it shares a creature type with this creature, you may reveal it. If you do, each opponent discards a card.",
    ))
}
