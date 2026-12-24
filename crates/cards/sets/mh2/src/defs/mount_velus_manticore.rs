use crate::ids::MOUNT_VELUS_MANTICORE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Aggregate, Amount, DamageTo, Effect, Objects, PlayerRef, ResolutionCost,
};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Mount Velus Manticore: At the beginning of combat on your turn, you may discard a card. When you do, this creature deals X damage to any target, where X is the number of card types the discarded card has.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOUNT_VELUS_MANTICORE,
        "Mount Velus Manticore",
        "{2}{R}{R}",
        &["Manticore"],
        3,
        4,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(Effect::seq(vec![
                    // Rule 205.2a: the types it has where it was discarded
                    // to, kept if it moves on (608.2h).
                    Effect::SetX(Amount::Aggregate {
                        over: Objects::named("paid"),
                        what: Aggregate::DistinctCardTypes,
                    }),
                    // Rule 603.12.
                    Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::any_target()],
                        effect: Box::new(Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Target(0),
                            amount: Amount::X,
                        }),
                    },
                ]))),
                otherwise: None,
            },
        )
        .with_text("At the beginning of combat on your turn, you may discard a card. When you do, this creature deals X damage to any target, where X is the number of card types the discarded card has."),
    )
}
