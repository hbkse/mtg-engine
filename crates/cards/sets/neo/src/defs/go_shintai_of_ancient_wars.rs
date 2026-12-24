use crate::helpers::*;
use crate::ids::GO_SHINTAI_OF_ANCIENT_WARS;
use mtg_engine_core::ability::{Ability, Keyword::FirstStrike, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Go-Shintai of Ancient Wars: First strike
// At the beginning of your end step, you may pay {1}. When you do, Go-Shintai of Ancient Wars deals X damage to target player or planeswalker, where X is the number of Shrines you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GO_SHINTAI_OF_ANCIENT_WARS,
        "Go-Shintai of Ancient Wars",
        "{2}{R}",
        &["Shrine"],
        2,
        2,
    )
    .legendary()
    .also_type(CardType::Enchantment)
    .with_keywords(&[FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                // Rule 603.12: "When you do".
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::player_or_planeswalker()],
                    effect: Box::new(Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: shrines_you_control(),
                    }),
                })),
                otherwise: None,
            },
        )
        .with_text("At the beginning of your end step, you may pay {1}. When you do, Go-Shintai of Ancient Wars deals X damage to target player or planeswalker, where X is the number of Shrines you control."),
    )
}
