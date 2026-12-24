use crate::helpers::*;
use crate::ids::AYULAS_INFLUENCE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Ayula's Influence: Discard a land card: Create a 2/2 green Bear creature token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(AYULAS_INFLUENCE, "Ayula's Influence", "{G}{G}{G}").with_ability(
        Ability::activated(
            vec![Cost::DiscardMatching(
                ObjectFilter::card_in_hand().with_type(CardType::Land),
            )],
            vec![],
            Effect::create_tokens(token("mh1", token_ids::BEAR_2_2_GREEN), 1),
        )
        .with_text("Discard a land card: Create a 2/2 green Bear creature token."),
    )
}
