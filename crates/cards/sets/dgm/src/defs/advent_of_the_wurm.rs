use crate::helpers::*;
use crate::ids::ADVENT_OF_THE_WURM;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Advent of the Wurm: Create a 5/5 green Wurm creature token with trample.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ADVENT_OF_THE_WURM, "Advent of the Wurm", "{1}{G}{G}{W}").spell(
        vec![],
        Effect::create_tokens(token("dgm", token_ids::WURM_5_5_GREEN_TRAMPLE), 1),
    )
}
