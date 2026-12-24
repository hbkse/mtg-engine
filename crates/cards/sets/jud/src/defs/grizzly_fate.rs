use crate::helpers::*;
use crate::ids::GRIZZLY_FATE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Grizzly Fate: Create two 2/2 green Bear creature tokens.
// Threshold — Create four 2/2 green Bear creature tokens instead if there are seven or more cards in your graveyard.
// Flashback {5}{G}{G} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    let bears = |n: u32| Effect::create_tokens(token("khm", token_ids::BEAR_2_2_GREEN), n);
    CardDefinition::sorcery(GRIZZLY_FATE, "Grizzly Fate", "{3}{G}{G}")
        .spell(vec![], Effect::if_else(threshold(), bears(4), bears(2)))
        .with_ability(Ability::flashback("{5}{G}{G}"))
}
