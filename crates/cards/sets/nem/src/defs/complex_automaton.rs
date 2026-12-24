use crate::helpers::*;
use crate::ids::COMPLEX_AUTOMATON;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Complex Automaton: At the beginning of your upkeep, if you control seven or more permanents, return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COMPLEX_AUTOMATON,
        "Complex Automaton",
        "{4}",
        &["Golem"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    // Rule 603.4: an intervening "if".
    .with_ability(
        Ability::triggered_if(
            Trigger::your_upkeep(),
            Condition::AmountAtLeast {
                amount: count(ObjectFilter::permanent().you_control()),
                n: 7,
            },
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("At the beginning of your upkeep, if you control seven or more permanents, return this creature to its owner's hand."),
    )
}
