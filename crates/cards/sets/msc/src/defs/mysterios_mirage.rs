use crate::helpers::*;
use crate::ids::MYSTERIOS_MIRAGE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::EventFilter;

// Mysterio's Mirage: At the beginning of your end step, if you discarded a card this turn, create a 3/3 blue Illusion Villain creature token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MYSTERIOS_MIRAGE, "Mysterio's Mirage", "{2}{U}")
.with_ability(Ability::triggered_if(
    Trigger::your_end_step(),
    Condition::happened_this_turn(EventFilter::discarded(Who::You)),
    vec![],
    Effect::create_tokens(token("msc", token_ids::ILLUSION_VILLAIN), 1),
).with_text("At the beginning of your end step, if you discarded a card this turn, create a 3/3 blue Illusion Villain creature token."))
}
