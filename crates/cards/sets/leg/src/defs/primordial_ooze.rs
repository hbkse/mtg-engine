use crate::helpers::*;
use crate::ids::PRIMORDIAL_OOZE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, DamageTo, Effect, Objects, PlayerRef, Quantity, ResolutionCost,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Primordial Ooze: This creature attacks each combat if able.
// At the beginning of your upkeep, put a +1/+1 counter on this creature. Then you may pay {X}, where X is the number of +1/+1 counters on it. If you don't, tap this creature and it deals X damage to you.
pub fn card() -> CardDefinition {
    let x = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(CounterKind::PlusOnePlusOne),
    };
    CardDefinition::creature(PRIMORDIAL_OOZE, "Primordial Ooze", "{R}", &["Ooze"], 1, 1)
        // Rule 508.1d.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::AttacksEachCombatIfAble,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![
                    plus_one_counter(Objects::This),
                    // Rule 118.12: X is computed as the cost is asked for.
                    Effect::PayOrElse {
                        payer: PlayerRef::Controller,
                        cost: ResolutionCost::ManaAmount { amount: x() },
                        then: None,
                        otherwise: Some(Box::new(Effect::seq(vec![
                            Effect::Tap(Objects::This),
                            Effect::DealDamage {
                                from: Objects::This,
                                to: DamageTo::Players(PlayerRef::Controller),
                                amount: x(),
                            },
                        ]))),
                    },
                ]),
            )
            .with_text("At the beginning of your upkeep, put a +1/+1 counter on this creature. Then you may pay {X}, where X is the number of +1/+1 counters on it. If you don't, tap this creature and it deals X damage to you."),
        )
}
