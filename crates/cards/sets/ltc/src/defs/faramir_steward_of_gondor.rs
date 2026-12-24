use crate::helpers::*;
use crate::ids::FARAMIR_STEWARD_OF_GONDOR;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Faramir, Steward of Gondor: Whenever a legendary creature you control with mana value 4 or greater enters, you become the monarch.
// At the beginning of your end step, if you're the monarch, create two 1/1 white Human Soldier creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FARAMIR_STEWARD_OF_GONDOR, "Faramir, Steward of Gondor", "{1}{W}{U}", &["Human", "Noble"], 2, 2).legendary()
.with_ability(Ability::triggered(Trigger::enters(creatures_you_control().supertype(Supertype::Legendary).min_mana_value(4)), vec![], Effect::become_monarch(PlayerRef::Controller)).with_text("Whenever a legendary creature you control with mana value 4 or greater enters, you become the monarch."))
.with_ability(Ability::triggered_if(Trigger::your_end_step(), Condition::you_are_the_monarch(), vec![], Effect::create_tokens(token("ltc", token_ids::HUMAN_SOLDIER_1_1_WHITE), 2)).with_text("At the beginning of your end step, if you're the monarch, create two 1/1 white Human Soldier creature tokens."))
}
