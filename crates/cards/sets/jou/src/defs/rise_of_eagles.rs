use crate::helpers::*;
use crate::ids::RISE_OF_EAGLES;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Rise of Eagles: Create two 2/2 blue Bird enchantment creature tokens with flying. Scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RISE_OF_EAGLES, "Rise of Eagles", "{4}{U}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(token("jou", token_ids::BIRD_2_2_BLUE_ENCHANTMENT_FLYING), 2),
            Effect::scry(1),
        ]),
    )
}
