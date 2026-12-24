use crate::helpers::*;
use crate::ids::WAITING_IN_THE_WEEDS;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Waiting in the Weeds: Each player creates a 1/1 green Cat creature token for each untapped Forest they control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WAITING_IN_THE_WEEDS, "Waiting in the Weeds", "{1}{G}{G}").spell(
        vec![],
        Effect::ForEachPlayer {
            players: PlayerRef::EachPlayer,
            effect: Box::new(Effect::CreateTokens {
                player: PlayerRef::ThatPlayer,
                token: Box::new(token("6ed", token_ids::CAT_1_1_GREEN)),
                count: count(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .subtype("Forest")
                        .tapped(false)
                        .controlled_by_that_player(),
                ),
                tapped: false,
                counters: vec![],
                attached_to: None,
            }),
        },
    )
}
