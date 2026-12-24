use crate::helpers::*;
use crate::ids::HURSKA_SWEET_TOOTH;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Hurska Sweet-Tooth: Whenever Hurska attacks, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// Whenever you gain life, you may pay {G/W}. When you do, target creature gets +X/+X until end of turn, where X is the amount of life you gained.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HURSKA_SWEET_TOOTH,
        "Hurska Sweet-Tooth",
        "{2}{G}",
        &["Bear"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(Trigger::this_attacks(), vec![], create_food())
            .with_text("Whenever Hurska attacks, create a Food token."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{G/W}"),
                    life: 0,
                },
                then: Some(Box::new(
                    // Rule 603.12: a reflexive trigger, its targets chosen as it triggers.
                    Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::creature()],
                        effect: Box::new(Effect::Pump {
                            what: Objects::Target(0),
                            power: Amount::EventAmount,
                            toughness: Amount::EventAmount,
                        }),
                    },
                )),
                otherwise: None,
            },
        )
        .with_text("Whenever you gain life, you may pay {G/W}. When you do, target creature gets +X/+X until end of turn, where X is the amount of life you gained."),
    )
}
