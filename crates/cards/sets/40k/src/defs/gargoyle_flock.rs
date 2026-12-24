use crate::helpers::*;
use crate::ids::GARGOYLE_FLOCK;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Gargoyle Flock: Flying
// Skyswarm — At the beginning of your end step, if a creature entered the battlefield under your control this turn, create a 1/1 blue Tyranid Gargoyle creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GARGOYLE_FLOCK, "Gargoyle Flock", "{2}{G}{U}", &["Tyranid", "Gargoyle"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            // Rule 603.4: an intervening "if" clause; 110.2: under your
            // control as it entered.
            Ability::triggered_if(
                Trigger::your_end_step(),
                Condition::happened_this_turn(EventFilter::enters(ObjectFilter::creature()).by(Who::You)),
                vec![],
                Effect::create_tokens(token("40k", token_ids::TYRANID_GARGOYLE), 1),
            )
            .with_text("Skyswarm — At the beginning of your end step, if a creature entered the battlefield under your control this turn, create a 1/1 blue Tyranid Gargoyle creature token with flying."),
        )
}
