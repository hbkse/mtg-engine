use crate::helpers::*;
use crate::ids::GATHER_THE_WHITE_LOTUS;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Gather the White Lotus: Create a 1/1 white Ally creature token for each Plains you control. Scry 2. (Look at the top two cards of your library, then put any number of them on the bottom and the rest on top in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GATHER_THE_WHITE_LOTUS, "Gather the White Lotus", "{4}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("tla", token_ids::ALLY)),
                count: count(ObjectFilter::permanent().subtype("Plains").you_control()),
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
            Effect::scry(2),
        ]),
    )
}
