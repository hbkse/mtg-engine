use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::target::TargetSpec;

use crate::ids::LEYLINE_TYRANT;

// Leyline Tyrant: Flying
// You don't lose unspent red mana as steps and phases end.
// When this creature dies, you may pay any amount of {R}. When you do, it deals that much damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LEYLINE_TYRANT, "Leyline Tyrant", "{2}{R}{R}", &["Dragon"], 4, 4)
        .with_keywords(&[Flying])
        // Rule 106.4.
        .with_ability(Ability::Static(StaticAbility::KeepUnspentMana {
            mana: Some(ManaType::Red),
            who: Who::You,
        }))
        // Rules 107.1c / 603.12: "that much" is the amount paid.
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::AnyAmountOf(Color::Red),
                    then: Some(Box::new(Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::any_target()],
                        effect: Box::new(Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Target(0),
                            amount: Amount::X,
                        }),
                    })),
                    otherwise: None,
                },
            )
            .with_text("When this creature dies, you may pay any amount of {R}. When you do, it deals that much damage to any target."),
        )
}
