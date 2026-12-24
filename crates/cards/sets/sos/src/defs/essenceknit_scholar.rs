use crate::helpers::*;
use crate::ids::ESSENCEKNIT_SCHOLAR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::EventFilter;

// Essenceknit Scholar: When this creature enters, create a 1/1 black and green Pest creature token with "Whenever this token attacks, you gain 1 life."
// At the beginning of your end step, if a creature died under your control this turn, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ESSENCEKNIT_SCHOLAR, "Essenceknit Scholar", "{B}{B/G}{G}", &["Dryad", "Warlock"], 3, 1)
        .with_ability(
            Ability::when_enters(Effect::create_tokens(token("sos", token_ids::PEST_1_1_BLACK_GREEN_WHENEVER_THIS_TOKEN_ATTACKS), 1))
                .with_text("When this creature enters, create a 1/1 black and green Pest creature token with \"Whenever this token attacks, you gain 1 life.\""),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                // Rule 603.10a: judged as it last existed on the
                // battlefield, so "under your control".
                Condition::happened_this_turn(EventFilter::dies(creatures_you_control())),
                vec![],
                Effect::draw(1),
            )
            .with_text("At the beginning of your end step, if a creature died under your control this turn, draw a card."),
        )
}
