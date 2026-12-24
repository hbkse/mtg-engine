use crate::helpers::*;
use crate::ids::TASTE_OF_DEATH;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Taste of Death: Each player sacrifices three creatures of their choice. You create three Food tokens.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TASTE_OF_DEATH, "Taste of Death", "{4}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::PlayerSacrifices {
                player: PlayerRef::EachPlayer,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(3),
            },
            Effect::create_tokens(token("eld", token_ids::FOOD), 3),
        ]),
    )
}
