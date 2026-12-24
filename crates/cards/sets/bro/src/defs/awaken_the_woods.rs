use crate::helpers::*;
use crate::ids::AWAKEN_THE_WOODS;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Awaken the Woods: Create X 1/1 green Forest Dryad land creature tokens. (They're affected by summoning sickness.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(AWAKEN_THE_WOODS, "Awaken the Woods", "{X}{G}{G}").spell(
        vec![],
        Effect::create_tokens_for(
            PlayerRef::Controller,
            token("bro", token_ids::FOREST_DRYAD),
            Amount::X,
        ),
    )
}
