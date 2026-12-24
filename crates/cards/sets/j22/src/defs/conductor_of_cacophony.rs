use crate::helpers::*;
use crate::ids::CONDUCTOR_OF_CACOPHONY;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Conductor of Cacophony: This creature enters with two +1/+1 counters on it.
// {B}, Remove a +1/+1 counter from this creature: It deals 1 damage to each other creature and each player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CONDUCTOR_OF_CACOPHONY, "Conductor of Cacophony", "{3}{B}", &["Demon"], 2, 1)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(2),
            condition: None,
        }))
        .with_ability(Ability::activated(
            vec![mana("{B}"), Cost::RemoveCounters { counter: CounterKind::PlusOnePlusOne, count: 1 }],
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Several(vec![
                    DamageTo::Each(ObjectFilter::creature().other()),
                    DamageTo::Players(PlayerRef::EachPlayer),
                ]),
                amount: Amount::Fixed(1),
            },
        ).with_text("{B}, Remove a +1/+1 counter from this creature: It deals 1 damage to each other creature and each player."))
}
