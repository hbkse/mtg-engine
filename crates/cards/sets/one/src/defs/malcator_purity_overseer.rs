use crate::helpers::*;
use crate::ids::MALCATOR_PURITY_OVERSEER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Malcator, Purity Overseer: When Malcator enters, create a 3/3 colorless Phyrexian Golem artifact creature token.
// At the beginning of your end step, if three or more artifacts entered the battlefield under your control this turn, create a 3/3 colorless Phyrexian Golem artifact creature token.
pub fn card() -> CardDefinition {
    let golem = || Effect::create_tokens(token("one", token_ids::PHYREXIAN_GOLEM), 1);
    CardDefinition::creature(
        MALCATOR_PURITY_OVERSEER,
        "Malcator, Purity Overseer",
        "{1}{W}{U}",
        &["Phyrexian", "Elephant", "Wizard"],
        1,
        1,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(golem()).with_text(
            "When Malcator enters, create a 3/3 colorless Phyrexian Golem artifact creature token.",
        ),
    )
    .with_ability(
        // Rule 603.4: an intervening "if", checked again on resolution.
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::AmountAtLeast {
                amount: Amount::count_this_turn(
                    EventFilter::enters(ObjectFilter::permanent().with_type(CardType::Artifact))
                        .by(Who::You),
                ),
                n: 3,
            },
            vec![],
            golem(),
        )
        .with_text("At the beginning of your end step, if three or more artifacts entered the battlefield under your control this turn, create a 3/3 colorless Phyrexian Golem artifact creature token."),
    )
}
