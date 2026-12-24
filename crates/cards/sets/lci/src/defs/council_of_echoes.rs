use crate::helpers::*;
use crate::ids::COUNCIL_OF_ECHOES;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Council of Echoes: Flying
// Descend 4 — When this creature enters, if there are four or more permanent cards in your graveyard, return up to one target nonland permanent other than this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COUNCIL_OF_ECHOES,
        "Council of Echoes",
        "{4}{U}{U}",
        &["Spirit", "Advisor"],
        4,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            // Rule 700.11 (descend 4): permanent cards in your graveyard now.
            Condition::AmountAtLeast {
                amount: count(permanent_card(FilterZone::Graveyard).you_control()),
                n: 4,
            },
            vec![TargetSpec::object(nonland_permanent().other()).optional()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("Descend 4 — When this creature enters, if there are four or more permanent cards in your graveyard, return up to one target nonland permanent other than this creature to its owner's hand."),
    )
}
