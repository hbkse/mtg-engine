use crate::helpers::*;
use crate::ids::SHADOWS_OF_THE_PAST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Shadows of the Past: Whenever a creature dies, scry 1. (Look at the top card of your library. You may put that card on the bottom.)
// {4}{B}: Each opponent loses 2 life and you gain 2 life. Activate only if there are four or more creature cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SHADOWS_OF_THE_PAST, "Shadows of the Past", "{1}{B}")
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature()),
                vec![],
                Effect::scry(1),
            )
            .with_text("Whenever a creature dies, scry 1."),
        )
        .with_ability(
            activated(
                vec![mana("{4}{B}")],
                vec![],
                drain(2),
                false,
                false,
                Some(Condition::AmountAtLeast {
                    amount: count(creature_card_in_your_graveyard()),
                    n: 4,
                }),
            )
            .with_text("{4}{B}: Each opponent loses 2 life and you gain 2 life. Activate only if there are four or more creature cards in your graveyard."),
        )
}
