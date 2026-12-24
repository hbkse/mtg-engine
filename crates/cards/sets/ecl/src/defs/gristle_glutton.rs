use crate::helpers::*;
use crate::ids::GRISTLE_GLUTTON;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};

// Gristle Glutton: {T}, Blight 1: Discard a card. If you do, draw a card. (To blight 1, put a -1/-1 counter on a creature you control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRISTLE_GLUTTON,
        "Gristle Glutton",
        "{1}{R}",
        &["Goblin", "Scout"],
        1,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::blight(1)],
            vec![],
            Effect::seq(vec![
                discard(1).named("discarded"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("discarded"),
                        n: 1,
                    },
                    Effect::draw(1),
                ),
            ]),
        )
        .with_text("{T}, Blight 1: Discard a card. If you do, draw a card."),
    )
}
