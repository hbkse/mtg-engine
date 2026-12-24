use crate::helpers::*;
use crate::ids::BEARSCAPE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Bearscape: {1}{G}, Exile two cards from your graveyard: Create a 2/2 green Bear creature token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BEARSCAPE, "Bearscape", "{1}{G}{G}").with_ability(
        Ability::activated(
            vec![
                mana("{1}{G}"),
                Cost::exile_cards(ObjectFilter::card_in_graveyard().you_own(), 2),
            ],
            vec![],
            Effect::create_tokens(token("khm", token_ids::BEAR_2_2_GREEN), 1),
        )
        .with_text(
            "{1}{G}, Exile two cards from your graveyard: Create a 2/2 green Bear creature token.",
        ),
    )
}
