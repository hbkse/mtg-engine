use crate::helpers::*;
use crate::ids::URABRASKS_ANOINTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Urabrask's Anointer: When this creature enters, it deals X damage to any target, where X is the number of permanents you control with oil counters on them.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        URABRASKS_ANOINTER,
        "Urabrask's Anointer",
        "{3}{R}",
        &["Phyrexian", "Wizard"],
        4,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: count(ObjectFilter::permanent().you_control().with_counter(oil())),
            },
        )
        .with_text("When this creature enters, it deals X damage to any target, where X is the number of permanents you control with oil counters on them."),
    )
}
