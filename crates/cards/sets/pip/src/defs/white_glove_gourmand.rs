use crate::helpers::*;
use crate::ids::WHITE_GLOVE_GOURMAND;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::*;

// White Glove Gourmand: When this creature enters, create two 1/1 white Human Soldier creature tokens.
// At the beginning of your end step, if another Human died under your control this turn, create a Food token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WHITE_GLOVE_GOURMAND, "White Glove Gourmand", "{2}{W}{B}", &["Human", "Noble"], 2, 2).with_ability(Ability::triggered(Trigger::this_enters(), vec![], Effect::create_tokens(token("pip", token_ids::HUMAN_SOLDIER_1_1_WHITE), 2)).with_text("When this creature enters, create two 1/1 white Human Soldier creature tokens.")).with_ability(Ability::triggered_if(Trigger::your_end_step(), // Rule 603.10a: judged as it last existed on the battlefield.
Condition::happened_this_turn(EventFilter::dies(ObjectFilter::permanent().subtype("Human").you_control().other())), vec![], Effect::create_tokens(token("pip", token_ids::FOOD), 1)).with_text("At the beginning of your end step, if another Human died under your control this turn, create a Food token."))
}
