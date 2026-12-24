use crate::helpers::*;
use crate::ids::LILIANAS_REAVER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Deathtouch, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Liliana's Reaver: Deathtouch
// Whenever this creature deals combat damage to a player, that player discards a card and you create a tapped 2/2 black Zombie creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LILIANAS_REAVER,
        "Liliana's Reaver",
        "{2}{B}{B}",
        &["Zombie"],
        4,
        3,
    )
    .with_keywords(&[Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                discard_for(1, PlayerRef::Triggering),
                Effect::CreateTokens {
                    player: PlayerRef::Controller,
                    token: Box::new(token("m14", token_ids::ZOMBIE_2_2_BLACK)),
                    count: Amount::Fixed(1),
                    tapped: true,
                    counters: vec![],
                    attached_to: None,
                },
            ]),
        )
        .with_text("Whenever this creature deals combat damage to a player, that player discards a card and you create a tapped 2/2 black Zombie creature token."),
    )
}
