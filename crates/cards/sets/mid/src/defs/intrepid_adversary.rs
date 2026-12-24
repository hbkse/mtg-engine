use crate::helpers::*;
use crate::ids::INTREPID_ADVERSARY;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity, ResolutionCost};

// Intrepid Adversary: Lifelink
// When this creature enters, you may pay {1}{W} any number of times. When you pay this cost one or more times, put that many valor counters on this creature.
// Creatures you control get +1/+1 for each valor counter on this creature.
pub fn card() -> CardDefinition {
    let valor = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(named("valor")),
    };
    CardDefinition::creature(
        INTREPID_ADVERSARY,
        "Intrepid Adversary",
        "{1}{W}",
        &["Human", "Scout"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Lifelink])
    // Rules 118.12 / 603.12a: one reflexive trigger, "that many" the
    // number of times paid.
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::ManaAnyNumberOfTimes(cost("{1}{W}")),
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![],
                    effect: Box::new(Effect::PutCounters {
                        on: Objects::This,
                        counter: named("valor"),
                        count: Amount::X,
                    }),
                })),
                otherwise: None,
            },
        )
        .with_text("When this creature enters, you may pay {1}{W} any number of times. When you pay this cost one or more times, put that many valor counters on this creature."),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: creatures_you_control(),
        power: valor(),
        toughness: valor(),
    }))
}
