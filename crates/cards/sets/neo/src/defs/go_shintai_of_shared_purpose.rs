use crate::helpers::*;
use crate::ids::GO_SHINTAI_OF_SHARED_PURPOSE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Go-Shintai of Shared Purpose: Vigilance
// At the beginning of your end step, you may pay {1}. If you do, create a 1/1 colorless Spirit creature token for each Shrine you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GO_SHINTAI_OF_SHARED_PURPOSE,
        "Go-Shintai of Shared Purpose",
        "{3}{W}",
        &["Shrine"],
        1,
        3,
    )
    .legendary()
    .also_type(CardType::Enchantment)
    .with_keywords(&[Vigilance])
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
                // Rule 608.2h: the Shrines are counted as this resolves.
                then: Some(Box::new(Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("neo", token_ids::SPIRIT_1_1_COLORLESS),
                    shrines_you_control(),
                ))),
                otherwise: None,
            },
        )
        .with_text("At the beginning of your end step, you may pay {1}. If you do, create a 1/1 colorless Spirit creature token for each Shrine you control."),
    )
}
