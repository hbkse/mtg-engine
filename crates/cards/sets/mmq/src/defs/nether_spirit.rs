use crate::helpers::*;
use crate::ids::NETHER_SPIRIT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};

// Nether Spirit: At the beginning of your upkeep, if this card is the only creature card in your graveyard, you may return this card to the battlefield.
pub fn card() -> CardDefinition {
    // "The only creature card": exactly one is there, and the ability works
    // only while this card is (rules 113.6k, 603.4).
    let creature_cards = |n: i32| Condition::AmountAtLeast {
        amount: count(creature_card_in_your_graveyard()),
        n,
    };
    CardDefinition::creature(
        NETHER_SPIRIT,
        "Nether Spirit",
        "{1}{B}{B}",
        &["Spirit"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered_from_graveyard(
            Trigger::your_upkeep(),
            Some(Condition::All(vec![
                creature_cards(1),
                Condition::Not(Box::new(creature_cards(2))),
            ])),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::put_onto_battlefield(Objects::This)),
            },
        )
        .with_text("At the beginning of your upkeep, if this card is the only creature card in your graveyard, you may return this card to the battlefield."),
    )
}
