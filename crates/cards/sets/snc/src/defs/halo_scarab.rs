use crate::helpers::*;
use crate::ids::HALO_SCARAB;
use crate::token_ids;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Halo Scarab: {2}, Exile this card from your graveyard: Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(HALO_SCARAB, "Halo Scarab", "{2}", &["Insect"], 2, 1)
        .also_type(CardType::Artifact)
        .with_ability(graveyard_ability(
            vec![mana("{2}"), Cost::ExileThis],
            Effect::create_tokens(token("snc", token_ids::TREASURE), 1),
            None,
            "{2}, Exile this card from your graveyard: Create a Treasure token.",
        ))
}
