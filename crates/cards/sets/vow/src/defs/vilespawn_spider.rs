use crate::helpers::*;
use crate::ids::VILESPAWN_SPIDER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Reach, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Vilespawn Spider: Reach
// At the beginning of your upkeep, mill a card.
// {2}{G}{U}, {T}, Sacrifice this creature: Create a 1/1 green Insect creature token for each creature card in your graveyard. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VILESPAWN_SPIDER,
        "Vilespawn Spider",
        "{G}{U}",
        &["Spider"],
        2,
        3,
    )
    .with_keywords(&[Reach])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(1),
            },
        )
        .with_text("At the beginning of your upkeep, mill a card."),
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{2}{G}{U}"), Cost::Tap, Cost::SacrificeThis],
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("vow", token_ids::INSECT_1_1_GREEN),
                count(creature_card_in_your_graveyard()),
            ),
        )
        .with_text("{2}{G}{U}, {T}, Sacrifice this creature: Create a 1/1 green Insect creature token for each creature card in your graveyard. Activate only as a sorcery."),
    )
}
