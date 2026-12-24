use crate::helpers::*;
use crate::ids::AUNTIE_BLYTE_BAD_INFLUENCE;
use mtg_engine_core::ability::{Ability, Cost, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Auntie Blyte, Bad Influence: Flying
// Whenever a source you control deals damage to you, put that many +1/+1 counters on Auntie Blyte.
// {1}{R}, {T}, Remove X +1/+1 counters from Auntie Blyte: It deals X damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AUNTIE_BLYTE_BAD_INFLUENCE, "Auntie Blyte, Bad Influence", "{2}{R}", &["Devil", "Advisor"], 2, 2)
        .legendary()
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::in_zone(FilterZone::Any).you_control(),
                None,
                DamageRecipient::Player(Who::You),
            ),
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::EventAmount,
            },
        ).with_text("Whenever a source you control deals damage to you, put that many +1/+1 counters on Auntie Blyte."))
        .with_ability(Ability::activated(
            vec![mana("{1}{R}"), Cost::Tap, Cost::RemoveXCounters(CounterKind::PlusOnePlusOne)],
            vec![TargetSpec::any_target()],
            Effect::DealDamage { from: Objects::This, to: DamageTo::Target(0), amount: Amount::X },
        ).with_text("{1}{R}, {T}, Remove X +1/+1 counters from Auntie Blyte: It deals X damage to any target."))
}
