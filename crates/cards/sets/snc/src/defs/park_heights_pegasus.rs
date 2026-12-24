use crate::ids::PARK_HEIGHTS_PEGASUS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::ObjectFilter;

// Park Heights Pegasus: Flying, trample
// Whenever this creature deals combat damage to a player, draw a card if you had two or more creatures enter the battlefield under your control this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PARK_HEIGHTS_PEGASUS,
        "Park Heights Pegasus",
        "{G}{W}",
        &["Pegasus"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::CountEvents {
                        // Rule 110.2: under your control as it entered.
                        event: EventFilter::enters(ObjectFilter::creature()).by(Who::You),
                        window: Window::ThisTurn,
                    },
                    n: 2,
                },
                Effect::draw(1),
            ),
        )
        .with_text("Whenever this creature deals combat damage to a player, draw a card if you had two or more creatures enter the battlefield under your control this turn."),
    )
}
