use crate::helpers::*;
use crate::ids::MIRKWOOD_NURTURER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mirkwood Nurturer: When this creature enters, return up to one other target permanent you control to its owner's hand. If you do, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MIRKWOOD_NURTURER,
        "Mirkwood Nurturer",
        "{2}{G/U}",
        &["Elf", "Ranger"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::permanent().you_control().other()).optional()],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)).named("returned"),
                // "If you do": a permanent was returned this way.
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("returned"),
                        n: 1,
                    },
                    plus_one_counter(Objects::This),
                ),
            ]),
        )
        .with_text("When this creature enters, return up to one other target permanent you control to its owner's hand. If you do, put a +1/+1 counter on this creature."),
    )
}
