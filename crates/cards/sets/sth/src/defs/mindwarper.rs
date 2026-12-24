use crate::helpers::*;
use crate::ids::MINDWARPER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mindwarper: This creature enters with three +1/+1 counters on it.
// {2}{B}, Remove a +1/+1 counter from this creature: Target player discards a card. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MINDWARPER, "Mindwarper", "{2}{B}{B}", &["Spirit"], 0, 0)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(3),
            condition: None,
        }))
        .with_ability(
            Ability::activated_sorcery(
                vec![
                    mana("{2}{B}"),
                    Cost::RemoveCounters {
                        counter: CounterKind::PlusOnePlusOne,
                        count: 1,
                    },
                ],
                vec![TargetSpec::player()],
                Effect::Discard {
                    player: PlayerRef::Target(0),
                    count: Some(Amount::Fixed(1)),
                },
            )
            .with_text("{2}{B}, Remove a +1/+1 counter from this creature: Target player discards a card. Activate only as a sorcery."),
        )
}
