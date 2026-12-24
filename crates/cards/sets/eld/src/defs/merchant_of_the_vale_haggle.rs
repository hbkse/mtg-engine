use crate::helpers::*;
use crate::ids::MERCHANT_OF_THE_VALE_HAGGLE;
use mtg_engine_core::ability::{Ability, Cost, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::{EventFilter, Window};

// Merchant of the Vale: {2}{R}, Discard a card: Draw a card.
// // Haggle: You may discard a card. If you do, draw a card. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERCHANT_OF_THE_VALE_HAGGLE,
        "Merchant of the Vale",
        "{2}{R}",
        &["Human", "Peasant"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}"), Cost::DiscardCard],
            vec![],
            Effect::draw(1),
        )
        .with_text("{2}{R}, Discard a card: Draw a card."),
    )
    .with_adventure(
        CardDefinition::instant(MERCHANT_OF_THE_VALE_HAGGLE, "Haggle", "{R}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        discard(1),
                        Effect::when(
                            Condition::Happened {
                                event: EventFilter::discarded(Who::You),
                                window: Window::ThisResolution,
                            },
                            Effect::draw(1),
                        ),
                    ])),
                },
            ),
    )
}
