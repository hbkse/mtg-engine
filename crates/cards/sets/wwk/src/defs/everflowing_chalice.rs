use crate::helpers::*;
use crate::ids::EVERFLOWING_CHALICE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Everflowing Chalice: Multikicker {2} (You may pay an additional {2} any number of times as you cast this spell.)
// This artifact enters with a charge counter on it for each time it was kicked.
// {T}: Add {C} for each charge counter on this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(EVERFLOWING_CHALICE, "Everflowing Chalice", "{0}")
        .with_ability(Ability::multikicker("{2}"))
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("charge"),
            count: times_kicked(),
            condition: None,
        }))
        .with_ability(tap_mana_ability(Effect::produce(
            ManaProduce::ChoiceCounted {
                options: vec![ManaType::Colorless],
                count: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(named("charge")),
                },
            },
        )))
}
