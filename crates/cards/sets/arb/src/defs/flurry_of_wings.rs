use crate::helpers::*;
use crate::ids::FLURRY_OF_WINGS;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Flurry of Wings: Create X 1/1 white Bird Soldier creature tokens with flying, where X is the number of attacking creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FLURRY_OF_WINGS, "Flurry of Wings", "{G}{W}{U}").spell(
        vec![],
        Effect::create_tokens_for(
            PlayerRef::Controller,
            token("arb", token_ids::BIRD_SOLDIER_1_1_WHITE),
            count(ObjectFilter::creature().attacking()),
        ),
    )
}
