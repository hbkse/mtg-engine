use crate::helpers::*;
use crate::ids::INK_DISSOLVER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Ink Dissolver: Kinship — At the beginning of your upkeep, you may look at the top card of your library. If it shares a creature type with this creature, you may reveal it. If you do, each opponent mills three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INK_DISSOLVER,
        "Ink Dissolver",
        "{1}{U}",
        &["Merfolk", "Wizard"],
        2,
        1,
    )
    .with_ability(kinship(
        Effect::Mill {
            player: PlayerRef::EachOpponent,
            count: Amount::Fixed(3),
        },
        "Kinship — At the beginning of your upkeep, you may look at the top card of your library. If it shares a creature type with this creature, you may reveal it. If you do, each opponent mills three cards.",
    ))
}
