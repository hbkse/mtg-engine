use crate::helpers::*;
use crate::ids::MAGMASAUR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Condition, DamageTo, Effect, Objects, PlayerRef, Quantity, ResolutionCost,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Magmasaur: This creature enters with five +1/+1 counters on it.
// At the beginning of your upkeep, you may remove a +1/+1 counter from this creature. If you don't, sacrifice this creature and it deals damage equal to the number of +1/+1 counters on it to each creature without flying and each player.
pub fn card() -> CardDefinition {
    let counters = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(CounterKind::PlusOnePlusOne),
    };
    CardDefinition::creature(
        MAGMASAUR,
        "Magmasaur",
        "{3}{R}{R}",
        &["Elemental", "Dinosaur"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(5),
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Perform {
                    effect: Box::new(Effect::RemoveCounters {
                        from: Objects::This,
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Fixed(1),
                    }),
                    payable: None,
                },
                then: None,
                otherwise: Some(Box::new(Effect::seq(vec![
                    Effect::sacrifice(Objects::This),
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Several(vec![
                            DamageTo::Each(
                                ObjectFilter::creature().without_keyword(Keyword::Flying),
                            ),
                            DamageTo::Players(PlayerRef::EachPlayer),
                        ]),
                        amount: counters(),
                    },
                ]))),
            },
        )
        .with_text("At the beginning of your upkeep, you may remove a +1/+1 counter from this creature. If you don't, sacrifice this creature and it deals damage equal to the number of +1/+1 counters on it to each creature without flying and each player."),
    )
}
