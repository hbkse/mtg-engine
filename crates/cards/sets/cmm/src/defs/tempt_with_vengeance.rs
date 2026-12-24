use crate::helpers::*;
use crate::ids::TEMPT_WITH_VENGEANCE;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Tempt with Vengeance: Tempting offer — Create X 1/1 red Elemental creature tokens with haste. Each opponent may create X 1/1 red Elemental creature tokens with haste. For each opponent who does, create X 1/1 red Elemental creature tokens with haste.
pub fn card() -> CardDefinition {
    let elementals = |player: PlayerRef| {
        Effect::create_tokens_for(
            player,
            token("cmm", token_ids::ELEMENTAL_1_1_RED_HASTE),
            Amount::X,
        )
    };
    CardDefinition::sorcery(TEMPT_WITH_VENGEANCE, "Tempt with Vengeance", "{X}{R}").spell(
        vec![],
        Effect::seq(vec![
            elementals(PlayerRef::Controller),
            // Two players: the one opponent who may, then you if they do.
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        elementals(PlayerRef::ThatPlayer),
                        elementals(PlayerRef::Controller),
                    ])),
                }),
            },
        ]),
    )
}
