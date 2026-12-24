use crate::helpers::*;
use crate::ids::WORTHY_KNIGHT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Worthy Knight: Whenever you cast a Knight spell, create a 1/1 white Human creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WORTHY_KNIGHT,
        "Worthy Knight",
        "{1}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().subtype("Knight")),
            vec![],
            Effect::create_tokens(token("eld", token_ids::HUMAN_1_1_WHITE), 1),
        )
        .with_text("Whenever you cast a Knight spell, create a 1/1 white Human creature token."),
    )
}
