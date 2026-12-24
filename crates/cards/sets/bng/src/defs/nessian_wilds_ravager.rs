use crate::ids::NESSIAN_WILDS_RAVAGER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Nessian Wilds Ravager: Tribute 6 (As this creature enters, an opponent of your choice may put six +1/+1 counters on it.)
// When this creature enters, if tribute wasn't paid, you may have this creature fight another target creature. (Each deals damage equal to its power to the other.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NESSIAN_WILDS_RAVAGER,
        "Nessian Wilds Ravager",
        "{4}{G}{G}",
        &["Hydra"],
        6,
        6,
    )
    .with_ability(Ability::tribute(6))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::tribute_not_paid(),
            vec![TargetSpec::creature().other()],
            Effect::Optional {
                effect: Box::new(Effect::Fight {
                    a: Objects::This,
                    b: Objects::Target(0),
                }),
            },
        )
        .with_text("When this creature enters, if tribute wasn't paid, you may have this creature fight another target creature. (Each deals damage equal to its power to the other.)"),
    )
}
