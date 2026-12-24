use crate::helpers::*;
use crate::ids::WHETSTONE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Whetstone: {3}: Each player mills two cards.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WHETSTONE, "Whetstone", "{3}").with_ability(
        Ability::activated(
            vec![mana("{3}")],
            vec![],
            Effect::Mill {
                player: PlayerRef::EachPlayer,
                count: Amount::Fixed(2),
            },
        )
        .with_text("{3}: Each player mills two cards."),
    )
}
