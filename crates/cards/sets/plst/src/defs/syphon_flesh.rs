use crate::helpers::*;
use crate::ids::SYPHON_FLESH;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Syphon Flesh: Each other player sacrifices a creature of their choice. You create a 2/2 black Zombie creature token for each creature sacrificed this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SYPHON_FLESH, "Syphon Flesh", "{4}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::PlayerSacrifices {
                player: PlayerRef::EachOpponent,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            }
            .named("sacrificed"),
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("soi", token_ids::ZOMBIE_2_2_BLACK),
                Amount::named("sacrificed"),
            ),
        ]),
    )
}
