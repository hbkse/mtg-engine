use crate::ids::GRIM_POPPET;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Grim Poppet: This creature enters with three -1/-1 counters on it.
// Remove a -1/-1 counter from this creature: Put a -1/-1 counter on another target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRIM_POPPET, "Grim Poppet", "{7}", &["Scarecrow"], 4, 4)
        .also_type(CardType::Artifact)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::MinusOneMinusOne,
            count: Amount::Fixed(3),
            condition: None,
        }))
        .with_ability(
            Ability::activated(
                vec![Cost::remove_counters_from(ObjectFilter::attached_self(), CounterKind::MinusOneMinusOne, 1)],
                vec![TargetSpec::object(ObjectFilter::creature().other())],
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::MinusOneMinusOne,
                    count: Amount::Fixed(1),
                },
            )
            .with_text("Remove a -1/-1 counter from this creature: Put a -1/-1 counter on another target creature."),
        )
}
