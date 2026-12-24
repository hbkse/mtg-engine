use crate::helpers::*;
use crate::ids::GO_SHINTAI_OF_LOST_WISDOM;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Go-Shintai of Lost Wisdom: Flying
// At the beginning of your end step, you may pay {1}. When you do, target player mills X cards, where X is the number of Shrines you control. (To mill a card, a player puts the top card of their library into their graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GO_SHINTAI_OF_LOST_WISDOM,
        "Go-Shintai of Lost Wisdom",
        "{1}{U}",
        &["Shrine"],
        0,
        4,
    )
    .legendary()
    .also_type(CardType::Enchantment)
    .with_keywords(&[Flying])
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
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::player()],
                    effect: Box::new(Effect::Mill {
                        player: PlayerRef::Target(0),
                        count: shrines_you_control(),
                    }),
                })),
                otherwise: None,
            },
        )
        .with_text("At the beginning of your end step, you may pay {1}. When you do, target player mills X cards, where X is the number of Shrines you control. (To mill a card, a player puts the top card of their library into their graveyard.)"),
    )
}
