use crate::ids::DRAMATISTS_PUPPET;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dramatist's Puppet: When this creature enters, for each kind of counter on target permanent, put another counter of that kind on it or remove one from it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DRAMATISTS_PUPPET, "Dramatist's Puppet", "{4}", &["Construct"], 2, 4)
        .also_type(CardType::Artifact)
        .with_ability(
            // Rules 122.6 / 608.2d: the choice is made for each kind.
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(ObjectFilter::permanent())],
                Effect::AnotherCounterOfEachKind {
                    target: 0,
                    or_remove: true,
                },
            )
            .with_text("When this creature enters, for each kind of counter on target permanent, put another counter of that kind on it or remove one from it."),
        )
}
