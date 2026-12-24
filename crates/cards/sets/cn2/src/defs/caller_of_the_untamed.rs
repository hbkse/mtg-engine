use crate::helpers::*;
use crate::ids::CALLER_OF_THE_UNTAMED;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Caller of the Untamed: Before you shuffle your deck to start the game, you may reveal this card from your deck and exile a creature card you drafted that isn't in your deck.
// {X}, {T}: Create a token that's a copy of a card you exiled with cards named Caller of the Untamed. X is the mana value of that card.
pub fn card() -> CardDefinition {
    // No card was drafted, so none is exiled "before you shuffle your deck to
    // start the game".
    CardDefinition::creature(
        CALLER_OF_THE_UNTAMED,
        "Caller of the Untamed",
        "{3}{G}",
        &["Elf", "Shaman"],
        2,
        4,
    )
    .with_ability(refers_to_the_draft())
    .with_ability(
        Ability::Activated(ActivatedAbility {
            // Rule 107.3c: X is defined by the text, not chosen.
            x_is: Some(Amount::Quantity {
                of: Objects::ExiledWithThis,
                what: Quantity::ManaValue,
            }),
            // No card was exiled before the game, so X is undefined and can't be
            // paid: the ability can't be activated (107.3c).
            condition: Some(Condition::AmountAtLeast {
                amount: count(ObjectFilter::card_in_exile().exiled_with_source()),
                n: 1,
            }),
            ..ActivatedAbility::new(
                vec![Cost::Mana(cost("{X}")), Cost::Tap],
                vec![],
                token_copy(Objects::ExiledWithThis, Default::default()),
            )
        })
        .with_text("{X}, {T}: Create a token that's a copy of a card you exiled with cards named Caller of the Untamed. X is the mana value of that card."),
    )
}
