use crate::helpers::*;
use crate::ids::SLINZA_THE_SPIKED_STAMPEDE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Slinza, the Spiked Stampede: Beast spells you cast cost {2} less to cast.
// Each other Beast creature you control enters with an additional +1/+1 counter on it.
// Whenever Slinza or another creature with power 4 or greater enters, you may pay {1}{R/G}. When you do, Slinza fights target creature you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLINZA_THE_SPIKED_STAMPEDE,
        "Slinza, the Spiked Stampede",
        "{4}{G}",
        &["Beast"],
        5,
        5,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().subtype("Beast"),
        amount: 2,
        per: None,
    }))
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: creatures_you_control().subtype("Beast").other(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::creature().min_power(4).other(),
            ])),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}{R/G}"),
                    life: 0,
                },
                then: Some(Box::new(
                    // Rule 603.12: a reflexive trigger, its targets chosen as it triggers.
                    Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::object(opponents_creature())],
                        effect: Box::new(Effect::Fight {
                            a: Objects::This,
                            b: Objects::Target(0),
                        }),
                    },
                )),
                otherwise: None,
            },
        )
        .with_text("Whenever Slinza or another creature with power 4 or greater enters, you may pay {1}{R/G}. When you do, Slinza fights target creature you don't control."),
    )
}
