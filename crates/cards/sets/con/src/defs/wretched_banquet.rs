use crate::ids::WRETCHED_BANQUET;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Wretched Banquet: Destroy target creature if it has the least power or is tied for least power among creatures on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WRETCHED_BANQUET, "Wretched Banquet", "{B}").spell(
        vec![TargetSpec::creature()],
        // Rule 208.1: the target counts itself among the creatures.
        Effect::Destroy(Objects::Matching(
            ObjectFilter::creature()
                .with(Predicate::IsTarget(0))
                .max_power_amount(Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::creature()),
                    what: Aggregate::LeastPower,
                }),
        )),
    )
}
