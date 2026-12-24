use crate::helpers::*;
use crate::ids::NECROTIC_HEX;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Necrotic Hex: Each player sacrifices six creatures of their choice. You create six tapped 2/2 black Zombie creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NECROTIC_HEX, "Necrotic Hex", "{6}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::PlayerSacrifices {
                player: PlayerRef::EachPlayer,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(6),
            },
            Effect::create_tokens(token("cmr", token_ids::ZOMBIE_2_2_BLACK), 6).tokens_tapped(),
        ]),
    )
}
