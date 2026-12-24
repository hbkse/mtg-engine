use crate::helpers::*;
use crate::ids::NULL_CALLER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Null Caller: {3}{B}, Exile a creature card from your graveyard: Create a tapped 2/2 black Zombie creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NULL_CALLER,
        "Null Caller",
        "{3}{B}",
        &["Vampire", "Shaman"],
        2,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{3}{B}"),
                Cost::ExileMatching(creature_card_in_your_graveyard()),
            ],
            vec![],
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("ogw", token_ids::ZOMBIE_2_2_BLACK)),
                count: Amount::Fixed(1),
                tapped: true,
                counters: vec![],
                attached_to: None,
            },
        )
        .with_text("{3}{B}, Exile a creature card from your graveyard: Create a tapped 2/2 black Zombie creature token."),
    )
}
