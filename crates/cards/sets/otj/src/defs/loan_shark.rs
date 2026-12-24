use crate::ids::LOAN_SHARK;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::ObjectFilter;

// Loan Shark: When this creature enters, if you've cast two or more spells this turn, draw a card.
// Plot {3}{U} (You may pay {3}{U} and exile this card from your hand. Cast it as a sorcery on a later turn without paying its mana cost. Plot only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOAN_SHARK,
        "Loan Shark",
        "{3}{U}",
        &["Shark", "Rogue"],
        3,
        4,
    )
    .with_ability(
        // Rule 603.4: an intervening "if".
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::AmountAtLeast {
                amount: Amount::CountEvents {
                    event: EventFilter::cast(Who::You, ObjectFilter::spell()),
                    window: Window::ThisTurn,
                },
                n: 2,
            },
            vec![],
            Effect::draw(1),
        )
        .with_text(
            "When this creature enters, if you've cast two or more spells this turn, draw a card.",
        ),
    )
    .with_ability(Ability::plot("{3}{U}"))
}
