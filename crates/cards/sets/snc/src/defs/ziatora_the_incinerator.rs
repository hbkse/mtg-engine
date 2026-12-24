use crate::helpers::*;
use crate::ids::ZIATORA_THE_INCINERATOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, DamageTo, Effect, Objects, PlayerRef, Quantity, ResolutionCost,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ziatora, the Incinerator: Flying
// At the beginning of your end step, you may sacrifice another creature. When you do, Ziatora deals damage equal to that creature's power to any target and you create three Treasure tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZIATORA_THE_INCINERATOR,
        "Ziatora, the Incinerator",
        "{3}{B}{R}{G}",
        &["Demon", "Dragon"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::creature().other(),
                },
                // Rule 603.12: a reflexive trigger; the power is the
                // sacrificed creature's as it last existed (608.2h).
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::any_target()],
                    effect: Box::new(Effect::seq(vec![
                        Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Target(0),
                            amount: Amount::Quantity {
                                // The reflexive ability inherits the parent's
                                // sacrificed permanent.
                                of: Objects::named("paid"),
                                what: Quantity::Power,
                            },
                        },
                        Effect::create_tokens(token("snc", token_ids::TREASURE), 3),
                    ])),
                })),
                otherwise: None,
            },
        )
        .with_text("At the beginning of your end step, you may sacrifice another creature. When you do, Ziatora deals damage equal to that creature's power to any target and you create three Treasure tokens."),
    )
}
