use crate::helpers::*;
use crate::ids::SURTLAND_FLINGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Condition, DamageTo, Effect, Objects, PlayerRef, Quantity, ResolutionCost,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Surtland Flinger: Whenever this creature attacks, you may sacrifice another creature. When you do, this creature deals damage equal to the sacrificed creature's power to any target. If the sacrificed creature was a Giant, this creature deals twice that much damage instead.
pub fn card() -> CardDefinition {
    let power = || Amount::Quantity {
        of: Objects::named("paid"),
        what: Quantity::Power,
    };
    CardDefinition::creature(
        SURTLAND_FLINGER,
        "Surtland Flinger",
        "{3}{R}{R}",
        &["Giant", "Berserker"],
        4,
        6,
    )
    .with_ability(
        Ability::when_attacks(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: creatures_you_control().other(),
            },
            then: Some(Box::new(Effect::ReflexiveTrigger {
                targets: vec![TargetSpec::any_target()],
                effect: Box::new(Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    // The sacrificed creature as it last existed (608.2h).
                    amount: Amount::IfElse {
                        condition: Box::new(Condition::Matches {
                            what: Objects::named("paid"),
                            filter: ObjectFilter::creature().subtype("Giant"),
                        }),
                        then: Box::new(Amount::Scaled(Box::new(power()), 2)),
                        otherwise: Box::new(power()),
                    },
                }),
            })),
            otherwise: None,
        })
        .with_text("Whenever this creature attacks, you may sacrifice another creature. When you do, this creature deals damage equal to the sacrificed creature's power to any target. If the sacrificed creature was a Giant, this creature deals twice that much damage instead."),
    )
}
