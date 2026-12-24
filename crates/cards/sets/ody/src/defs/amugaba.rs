use crate::helpers::*;
use crate::ids::AMUGABA;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Amugaba: Flying
// {2}{U}, Discard a card: Return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AMUGABA, "Amugaba", "{5}{U}{U}", &["Illusion"], 6, 6)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![mana("{2}{U}"), Cost::DiscardCard],
                vec![],
                Effect::ReturnToHand(Objects::This),
            )
            .with_text("{2}{U}, Discard a card: Return this creature to its owner's hand."),
        )
}
