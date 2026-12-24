use crate::helpers::*;
use crate::ids::VOID_ATTENDANT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Void Attendant: Devoid (This card has no color.)
// {1}{G}, Put a card an opponent owns from exile into that player's graveyard: Create a 1/1 colorless Eldrazi Scion creature token. It has "Sacrifice this token: Add {C}."
pub fn card() -> CardDefinition {
    CardDefinition::creature(VOID_ATTENDANT, "Void Attendant", "{2}{G}", &["Eldrazi", "Processor"], 2, 3)
        .devoid()
        // Rules 118.3 / 602.2b.
        .with_ability(
            Ability::activated(
                vec![mana("{1}{G}"), Cost::put_into_graveyard(opponent_card_in_exile(), 1)],
                vec![],
                Effect::create_tokens(token("bfz", token_ids::ELDRAZI_SCION), 1),
            )
            .with_text("{1}{G}, Put a card an opponent owns from exile into that player's graveyard: Create a 1/1 colorless Eldrazi Scion creature token. It has \"Sacrifice this token: Add {C}.\""),
        )
}
