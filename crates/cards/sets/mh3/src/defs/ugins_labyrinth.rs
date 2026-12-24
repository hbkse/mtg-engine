use crate::helpers::*;
use crate::ids::UGINS_LABYRINTH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType::Colorless;
use mtg_engine_core::target::ObjectFilter;

// Ugin's Labyrinth: Imprint — When this land enters, you may exile a colorless card with mana value 7 or greater from your hand.
// {T}: Add {C}. If a card is exiled with this land, add {C}{C} instead.
// {T}: Return the exiled card to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::land(UGINS_LABYRINTH, "Ugin's Labyrinth")
        .with_ability(
            Ability::when_enters(imprint_from_hand(
                ObjectFilter::card_in_hand().colorless().min_mana_value(7),
            ))
            .with_text("Imprint — When this land enters, you may exile a colorless card with mana value 7 or greater from your hand."),
        )
        // Rule 607.2a: linked to the ability above.
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::if_else(
                Condition::AmountAtLeast {
                    amount: count(ObjectFilter::card_in_exile().exiled_with_source()),
                    n: 1,
                },
                Effect::produce(ManaProduce::Fixed(vec![Colorless, Colorless])),
                Effect::produce(ManaProduce::Fixed(vec![Colorless])),
            ),
        ))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::ReturnToHand(Objects::ExiledWithThis),
            )
            .with_text("{T}: Return the exiled card to its owner's hand."),
        )
}
