use crate::helpers::*;
use crate::ids::CAT_GATOR;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cat-Gator: Lifelink
// When this creature enters, it deals damage equal to the number of Swamps you control to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAT_GATOR,
        "Cat-Gator",
        "{6}{B}",
        &["Fish", "Crocodile"],
        3,
        2,
    )
    .with_keywords(&[Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: count(ObjectFilter::permanent().subtype("Swamp").you_control()),
            },
        )
        .with_text("When this creature enters, it deals damage equal to the number of Swamps you control to any target."),
    )
}
