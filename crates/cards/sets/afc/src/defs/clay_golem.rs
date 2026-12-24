use crate::helpers::*;
use crate::ids::CLAY_GOLEM;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Clay Golem: {6}, Roll a d8: Monstrosity X, where X is the result. (If this creature isn't monstrous, put X +1/+1 counters on it and it becomes monstrous.)
// Berserk — When this creature becomes monstrous, destroy target permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CLAY_GOLEM, "Clay Golem", "{4}", &["Golem"], 4, 4)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{6}"), Cost::RollDie { sides: 8 }],
                vec![],
                Effect::Monstrosity {
                    what: Objects::This,
                    n: Amount::X,
                },
            )
            .with_text("{6}, Roll a d8: Monstrosity X, where X is the result. (If this creature isn't monstrous, put X +1/+1 counters on it and it becomes monstrous.)"),
        )
        .with_ability(
            Ability::triggered(
                Trigger::becomes_monstrous(ObjectFilter::attached_self()),
                vec![TargetSpec::object(ObjectFilter::permanent())],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("Berserk — When this creature becomes monstrous, destroy target permanent."),
        )
}
