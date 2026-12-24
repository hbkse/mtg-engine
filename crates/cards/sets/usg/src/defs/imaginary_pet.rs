use crate::helpers::*;
use crate::ids::IMAGINARY_PET;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Imaginary Pet: At the beginning of your upkeep, if you have a card in hand, return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IMAGINARY_PET,
        "Imaginary Pet",
        "{1}{U}",
        &["Illusion"],
        4,
        4,
    )
    .with_ability(
        // Rule 603.4: an intervening "if" clause.
        Ability::triggered_if(
            Trigger::your_upkeep(),
            Condition::AmountAtLeast {
                amount: count(ObjectFilter::card_in_hand().you_control()),
                n: 1,
            },
            vec![],
            Effect::ReturnToHand(Objects::Matching(ObjectFilter::attached_self())),
        )
        .with_text("At the beginning of your upkeep, if you have a card in hand, return this creature to its owner's hand."),
    )
}
