use crate::helpers::*;
use crate::ids::MONOSKELION;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Monoskelion: This creature enters with a +1/+1 counter on it.
// {1}, Remove a +1/+1 counter from this creature: It deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MONOSKELION, "Monoskelion", "{2}", &["Construct"], 1, 1)
        .also_type(CardType::Artifact)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            condition: None,
        }))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}"),
                    Cost::RemoveCounters {
                        counter: CounterKind::PlusOnePlusOne,
                        count: 1,
                    },
                ],
                vec![TargetSpec::any_target()],
                Effect::damage(1, 0),
            )
            .with_text(
                "{1}, Remove a +1/+1 counter from this creature: It deals 1 damage to any target.",
            ),
        )
}
