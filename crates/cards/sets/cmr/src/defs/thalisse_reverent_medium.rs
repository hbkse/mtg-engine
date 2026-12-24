use crate::helpers::*;
use crate::ids::THALISSE_REVERENT_MEDIUM;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Thalisse, Reverent Medium: At the beginning of each end step, create X 1/1 white Spirit creature tokens with flying, where X is the number of tokens you created this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THALISSE_REVERENT_MEDIUM, "Thalisse, Reverent Medium", "{3}{W}{B}", &["Human", "Cleric"], 3, 4)
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("cmr", token_ids::SPIRIT_1_1_WHITE_FLYING),
                // Rule 111.2: whoever creates a token owns it. Rule 608.3f:
                // a copy of a permanent spell becomes a token as it resolves,
                // from the stack, and isn't "created".
                Amount::count_this_turn(
                    EventFilter::enters(ObjectFilter::permanent().you_own().token(true))
                        .without(EventPredicate::From(FilterZone::Stack)),
                ),
            ),
        )
        .with_text("At the beginning of each end step, create X 1/1 white Spirit creature tokens with flying, where X is the number of tokens you created this turn."),
    )
}
