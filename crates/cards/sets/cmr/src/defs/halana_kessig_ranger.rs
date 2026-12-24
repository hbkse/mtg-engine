use crate::helpers::*;
use crate::ids::HALANA_KESSIG_RANGER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, DamageTo, Effect, Objects, PlayerRef, Quantity, ResolutionCost,
};
use mtg_engine_core::target::TargetSpec;

// Halana, Kessig Ranger: Reach
// Whenever another creature you control enters, you may pay {2}. When you do, that creature deals damage equal to its power to target creature.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HALANA_KESSIG_RANGER,
        "Halana, Kessig Ranger",
        "{3}{G}",
        &["Human", "Archer", "Ranger"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Reach, Keyword::Partner])
    .with_ability(
        Ability::triggered(
            another_creature_enters(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                // Rules 603.12 / 608.2h: its power as the reflexive ability
                // resolves, or as it last existed on the battlefield.
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::creature()],
                    effect: Box::new(Effect::DealDamage {
                        from: Objects::Triggering,
                        to: DamageTo::Target(0),
                        amount: Amount::Quantity {
                            of: Objects::Triggering,
                            what: Quantity::Power,
                        },
                    }),
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever another creature you control enters, you may pay {2}. When you do, that creature deals damage equal to its power to target creature."),
    )
}
