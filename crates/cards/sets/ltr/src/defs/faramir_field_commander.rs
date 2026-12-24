use crate::helpers::*;
use crate::ids::FARAMIR_FIELD_COMMANDER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::*;

// Faramir, Field Commander: At the beginning of your end step, if a creature died under your control this turn, draw a card.
// Whenever the Ring tempts you, if you chose a creature other than Faramir as your Ring-bearer, create a 1/1 white Human Soldier creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FARAMIR_FIELD_COMMANDER, "Faramir, Field Commander", "{3}{W}", &["Human", "Soldier"], 3, 3)
    .legendary()
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            // Rule 603.10a: judged as it last existed on the battlefield, so
            // "under your control".
            Condition::happened_this_turn(EventFilter::dies(creatures_you_control())),
            vec![],
            Effect::draw(1),
        )
        .with_text("At the beginning of your end step, if a creature died under your control this turn, draw a card."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_choose_ring_bearer(ObjectFilter::creature().other()),
            vec![],
            Effect::create_tokens(token("ltr", token_ids::HUMAN_SOLDIER_1_1_WHITE), 1),
        )
        .with_text("Whenever the Ring tempts you, if you chose a creature other than Faramir as your Ring-bearer, create a 1/1 white Human Soldier creature token."),
    )
}
