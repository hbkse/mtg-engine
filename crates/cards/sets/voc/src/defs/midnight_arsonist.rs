use crate::helpers::*;
use crate::ids::MIDNIGHT_ARSONIST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Midnight Arsonist: When this creature enters, destroy up to X target artifacts without mana abilities, where X is the number of Vampires you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MIDNIGHT_ARSONIST,
        "Midnight Arsonist",
        "{3}{R}",
        &["Vampire"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            // Rule 605.1: activated and triggered mana abilities both count.
            vec![
                TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .with(Predicate::Not(Box::new(Predicate::HasManaAbility))),
                )
                .up_to(count(
                    ObjectFilter::permanent().subtype("Vampire").you_control(),
                )),
            ],
            Effect::Destroy(Objects::EachTarget),
        )
        .with_text("When this creature enters, destroy up to X target artifacts without mana abilities, where X is the number of Vampires you control."),
    )
}
