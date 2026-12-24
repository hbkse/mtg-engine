use crate::helpers::*;
use crate::ids::AWAKEN_THE_ERSTWHILE;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Awaken the Erstwhile: Each player discards all the cards in their hand, then creates that many 2/2 black Zombie creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(AWAKEN_THE_ERSTWHILE, "Awaken the Erstwhile", "{3}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Discard {
                player: PlayerRef::EachPlayer,
                count: None,
            },
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::create_tokens_for(
                    PlayerRef::ThatPlayer,
                    token("rna", token_ids::ZOMBIE_2_2_BLACK),
                    discarded_by_that_player(),
                )),
            },
        ]),
    )
}
