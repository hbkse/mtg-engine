use crate::ids::NESSIAN_DEMOLOK;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Nessian Demolok: Tribute 3 (As this creature enters, an opponent of your choice may put three +1/+1 counters on it.)
// When this creature enters, if tribute wasn't paid, destroy target noncreature permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NESSIAN_DEMOLOK, "Nessian Demolok", "{3}{G}{G}", &["Beast"], 3, 3)
        .with_ability(Ability::tribute(3))
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::tribute_not_paid(),
                vec![TargetSpec::object(ObjectFilter::permanent().with(
                    Predicate::Not(Box::new(Predicate::Type(vec![CardType::Creature]))),
                ))],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("When this creature enters, if tribute wasn't paid, destroy target noncreature permanent."),
        )
}
