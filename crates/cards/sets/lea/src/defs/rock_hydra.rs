use crate::helpers::*;
use crate::ids::ROCK_HYDRA;
use mtg_engine_core::ability::{Ability, PreventionAmount, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageShield, DamageTo, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Rock Hydra: This creature enters with X +1/+1 counters on it.
// For each 1 damage that would be dealt to this creature, if it has a +1/+1 counter on it, remove a +1/+1 counter from it and prevent that 1 damage.
// {R}: Prevent the next 1 damage that would be dealt to this creature this turn.
// {R}{R}{R}: Put a +1/+1 counter on this creature. Activate only during your upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ROCK_HYDRA, "Rock Hydra", "{X}{R}{R}", &["Hydra"], 0, 0)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::X,
            condition: None,
        }))
        // Rule 615.1a.
        .with_ability(Ability::Static(StaticAbility::Prevent {
            combat: None,
            to: Some(ObjectFilter::attached_self()),
            to_player: None,
            from: None,
            amount: PreventionAmount::OnePerCounter(CounterKind::PlusOnePlusOne),
            then: None,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{R}")],
                vec![],
                DamageShield::to(DamageTo::Each(ObjectFilter::attached_self()))
                    .next(Amount::Fixed(1))
                    .effect(),
            )
            .with_text("{R}: Prevent the next 1 damage that would be dealt to this creature this turn."),
        )
        .with_ability({
            let Ability::Activated(mut a) = Ability::activated(
                vec![mana("{R}{R}{R}")],
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                },
            ) else {
                unreachable!()
            };
            a.condition = Some(Condition::All(vec![
                Condition::YourTurn,
                Condition::DuringStep(mtg_engine_core::turn::Step::Upkeep),
            ]));
            Ability::Activated(a).with_text(
                "{R}{R}{R}: Put a +1/+1 counter on this creature. Activate only during your upkeep.",
            )
        })
}
