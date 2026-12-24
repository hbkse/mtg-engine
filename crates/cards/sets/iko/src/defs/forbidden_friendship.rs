use crate::helpers::*;
use crate::ids::FORBIDDEN_FRIENDSHIP;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Forbidden Friendship: Create a 1/1 red Dinosaur creature token with haste and a 1/1 white Human Soldier creature token.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FORBIDDEN_FRIENDSHIP, "Forbidden Friendship", "{1}{R}").spell(
        vec![],
        Effect::create_together(vec![
            Effect::create_tokens(token("iko", token_ids::DINOSAUR_1_1_RED), 1),
            Effect::create_tokens(token("iko", token_ids::HUMAN_SOLDIER_1_1_WHITE), 1),
        ]),
    )
}
