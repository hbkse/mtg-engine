use crate::helpers::*;
use crate::ids::CONSUMING_BLOB;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};

// Consuming Blob: Consuming Blob's power is equal to the number of card types among cards in your graveyard and its toughness is equal to that number plus 1.
// At the beginning of your end step, create a green Ooze creature token with "This token's power is equal to the number of card types among cards in your graveyard and its toughness is equal to that number plus 1."
pub fn card() -> CardDefinition {
    CardDefinition::creature(CONSUMING_BLOB, "Consuming Blob", "{3}{G}{G}", &["Ooze"], 0, 0)
        .star_pt(true, true)
        .with_ability(Ability::Static(StaticAbility::CharacteristicPowerToughness {
            power: card_types_in_your_graveyard(),
            toughness: Amount::Plus(Box::new(card_types_in_your_graveyard()), 1),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::create_tokens(token("mid", token_ids::OOZE_X_X_1_GREEN), 1),
            )
            .with_text("At the beginning of your end step, create a green Ooze creature token with \"This token's power is equal to the number of card types among cards in your graveyard and its toughness is equal to that number plus 1.\""),
        )
}
