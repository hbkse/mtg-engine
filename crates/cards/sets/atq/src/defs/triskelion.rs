use crate::ids::TRISKELION;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Triskelion: This creature enters with three +1/+1 counters on it.
// Remove a +1/+1 counter from this creature: It deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TRISKELION, "Triskelion", "{6}", &["Construct"], 1, 1)
        .also_type(Artifact)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(3),
            condition: None,
        }))
        .with_ability(
            Ability::activated(
                vec![Cost::RemoveCounters {
                    counter: CounterKind::PlusOnePlusOne,
                    count: 1,
                }],
                vec![TargetSpec::any_target()],
                Effect::damage(1, 0),
            )
            .with_text(
                "Remove a +1/+1 counter from this creature: It deals 1 damage to any target.",
            ),
        )
}
