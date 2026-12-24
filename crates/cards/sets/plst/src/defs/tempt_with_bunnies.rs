use crate::helpers::*;
use crate::ids::TEMPT_WITH_BUNNIES;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Tempt with Bunnies: Tempting Offer — Draw a card and create a 1/1 white Rabbit creature token. Then each opponent may draw a card and create a 1/1 white Rabbit creature token. For each opponent who does, you draw a card and you create a 1/1 white Rabbit creature token.
pub fn card() -> CardDefinition {
    let offer = |player| {
        vec![
            Effect::DrawCards {
                player,
                count: Amount::Fixed(1),
            },
            Effect::create_tokens_for(player, token("blb", token_ids::RABBIT), Amount::Fixed(1)),
        ]
    };
    let accepted: Vec<Effect> = [PlayerRef::ThatPlayer, PlayerRef::Controller]
        .into_iter()
        .flat_map(offer)
        .collect();
    let mut effects = offer(PlayerRef::Controller);
    effects.push(Effect::ForEachPlayer {
        players: PlayerRef::EachOpponent,
        effect: Box::new(Effect::ChosenBy {
            chooser: PlayerRef::ThatPlayer,
            effect: Box::new(Effect::Optional {
                effect: Box::new(Effect::seq(accepted)),
            }),
        }),
    });
    CardDefinition::sorcery(TEMPT_WITH_BUNNIES, "Tempt with Bunnies", "{2}{W}")
        .spell(vec![], Effect::seq(effects))
}
