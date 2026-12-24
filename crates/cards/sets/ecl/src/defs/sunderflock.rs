use crate::ids::SUNDERFLOCK;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sunderflock: This spell costs {X} less to cast, where X is the greatest mana value among Elementals you control.
// Flying
// When this creature enters, if you cast it, return all non-Elemental creatures to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUNDERFLOCK,
        "Sunderflock",
        "{7}{U}{U}",
        &["Elemental"],
        5,
        5,
    )
    .with_ability(Ability::CostsLessBy(Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::permanent().you_control().subtype("Elemental")),
        what: Aggregate::GreatestManaValue,
    }))
    .with_keywords(&[Flying])
    .with_ability(
        // Rule 603.4: an intervening "if" clause.
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::YouCastIt,
            vec![],
            Effect::ReturnToHand(Objects::Matching(
                ObjectFilter::creature().except(ObjectFilter::creature().subtype("Elemental")),
            )),
        )
        .with_text("When this creature enters, if you cast it, return all non-Elemental creatures to their owners' hands."),
    )
}
