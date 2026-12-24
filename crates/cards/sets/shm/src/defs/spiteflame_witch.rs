use crate::helpers::*;
use crate::ids::SPITEFLAME_WITCH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Spiteflame Witch: {B}{R}: Each player loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPITEFLAME_WITCH,
        "Spiteflame Witch",
        "{1}{B/R}",
        &["Elemental", "Shaman"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}{R}")],
            vec![],
            Effect::LoseLife {
                player: PlayerRef::EachPlayer,
                amount: Amount::Fixed(1),
            },
        )
        .with_text("{B}{R}: Each player loses 1 life."),
    )
}
