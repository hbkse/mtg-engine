use crate::helpers::*;
use crate::ids::ORACLE_OF_DUST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;

// Oracle of Dust: Devoid (This card has no color.)
// {2}, Put a card an opponent owns from exile into that player's graveyard: Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ORACLE_OF_DUST, "Oracle of Dust", "{4}{U}", &["Eldrazi", "Processor"], 3, 5)
        .devoid()
        // Rules 118.3 / 602.2b.
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::put_into_graveyard(opponent_card_in_exile(), 1)],
                vec![],
                loot(),
            )
            .with_text("{2}, Put a card an opponent owns from exile into that player's graveyard: Draw a card, then discard a card."),
        )
}
