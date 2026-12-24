use crate::helpers::*;
use crate::ids::KIRTARS_WRATH;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Kirtar's Wrath: Destroy all creatures. They can't be regenerated.
// Threshold — If there are seven or more cards in your graveyard, instead destroy all creatures, then create two 1/1 white Spirit creature tokens with flying. Creatures destroyed this way can't be regenerated.
pub fn card() -> CardDefinition {
    let wrath = || Effect::destroy_no_regeneration(Objects::Matching(ObjectFilter::creature()));
    CardDefinition::sorcery(KIRTARS_WRATH, "Kirtar's Wrath", "{4}{W}{W}").spell(
        vec![],
        Effect::if_else(
            threshold(),
            Effect::seq(vec![
                wrath(),
                Effect::create_tokens(token("dka", token_ids::SPIRIT_1_1_WHITE_FLYING), 2),
            ]),
            wrath(),
        ),
    )
}
