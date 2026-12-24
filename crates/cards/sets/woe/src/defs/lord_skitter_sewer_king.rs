use crate::helpers::*;
use crate::ids::LORD_SKITTER_SEWER_KING;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Lord Skitter, Sewer King: Whenever another Rat you control enters, exile up to one target card from an opponent's graveyard.
// At the beginning of combat on your turn, create a 1/1 black Rat creature token with "This token can't block."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LORD_SKITTER_SEWER_KING,
        "Lord Skitter, Sewer King",
        "{2}{B}",
        &["Rat", "Noble"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .subtype("Rat")
                    .you_control()
                    .other(),
            ),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::Opponent),
            )
            .optional()],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("Whenever another Rat you control enters, exile up to one target card from an opponent's graveyard."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::create_tokens(
                token("woe", token_ids::RAT_1_1_BLACK_THIS_TOKEN_CANT_BLOCK),
                1,
            ),
        )
        .with_text("At the beginning of combat on your turn, create a 1/1 black Rat creature token with \"This token can't block.\""),
    )
}
