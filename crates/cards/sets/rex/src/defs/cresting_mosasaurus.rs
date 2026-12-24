use crate::helpers::*;
use crate::ids::CRESTING_MOSASAURUS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Cresting Mosasaurus: Emerge {6}{U} (You may cast this spell by sacrificing a creature and paying the emerge cost reduced by that creature's mana value.)
// When this creature enters, if you cast it, return each non-Dinosaur creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRESTING_MOSASAURUS,
        "Cresting Mosasaurus",
        "{6}{U}{U}",
        &["Dinosaur"],
        4,
        8,
    )
    .with_ability(Ability::emerge("{6}{U}"))
    .with_ability(
        // Rule 603.4: an intervening "if" clause.
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::WasCast,
            vec![],
            Effect::ReturnToHand(Objects::Matching(
                ObjectFilter::creature().except(ObjectFilter::creature().subtype("Dinosaur")),
            )),
        )
        .with_text("When this creature enters, if you cast it, return each non-Dinosaur creature to its owner's hand."),
    )
}
