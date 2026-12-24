use crate::helpers::*;
use crate::ids::HOWL_OF_THE_NIGHT_PACK;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Howl of the Night Pack: Create a 2/2 green Wolf creature token for each Forest you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HOWL_OF_THE_NIGHT_PACK, "Howl of the Night Pack", "{6}{G}").spell(
        vec![],
        Effect::CreateTokens {
            player: PlayerRef::Controller,
            token: Box::new(token("m10", token_ids::WOLF_2_2_GREEN)),
            count: count(ObjectFilter::permanent().subtype("Forest").you_control()),
            tapped: false,
            counters: vec![],
            attached_to: None,
        },
    )
}
