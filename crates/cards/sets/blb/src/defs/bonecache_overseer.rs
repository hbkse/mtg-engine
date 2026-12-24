use crate::helpers::*;
use crate::ids::BONECACHE_OVERSEER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::ObjectFilter;

// Bonecache Overseer: {T}, Pay 1 life: Draw a card. Activate only if three or more cards left your graveyard this turn or if you've sacrificed a Food this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BONECACHE_OVERSEER,
        "Bonecache Overseer",
        "{B}",
        &["Squirrel", "Warlock"],
        1,
        1,
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::Any(vec![
                Condition::AmountAtLeast {
                    amount: Amount::CountEvents {
                        event: card_leaves_your_graveyard(),
                        window: Window::ThisTurn,
                    },
                    n: 3,
                },
                Condition::happened_this_turn(
                    EventFilter::new(EventKind::Sacrificed)
                        .object(ObjectFilter::permanent().subtype("Food"))
                        .by(Who::You),
                ),
            ])),
            ..ActivatedAbility::new(vec![Cost::Tap, Cost::PayLife(1)], vec![], Effect::draw(1))
        })
        .with_text("{T}, Pay 1 life: Draw a card. Activate only if three or more cards left your graveyard this turn or if you've sacrificed a Food this turn."),
    )
}
