use crate::helpers::*;
use crate::ids::DONATELLO_TURTLE_TECHIE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Donatello, Turtle Techie: When Donatello enters, if you control an artifact, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DONATELLO_TURTLE_TECHIE,
        "Donatello, Turtle Techie",
        "{3}{U}",
        &["Mutant", "Ninja", "Turtle"],
        3,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            control_at_least(ObjectFilter::permanent().with_type(CardType::Artifact), 1),
            vec![],
            Effect::draw(1),
        )
        .with_text("When Donatello enters, if you control an artifact, draw a card."),
    )
}
