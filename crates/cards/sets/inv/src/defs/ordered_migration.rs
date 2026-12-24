use crate::helpers::*;
use crate::ids::ORDERED_MIGRATION;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Ordered Migration: Domain — Create a 1/1 blue Bird creature token with flying for each basic land type among lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ORDERED_MIGRATION, "Ordered Migration", "{3}{W}{U}").spell(
        vec![],
        Effect::create_tokens_for(
            PlayerRef::Controller,
            token("inv", token_ids::BIRD_1_1_BLUE_FLYING),
            domain(),
        ),
    )
}
