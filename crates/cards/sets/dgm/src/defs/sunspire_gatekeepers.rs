use crate::helpers::*;
use crate::ids::SUNSPIRE_GATEKEEPERS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Sunspire Gatekeepers: When this creature enters, if you control two or more Gates, create a 2/2 white Knight creature token with vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUNSPIRE_GATEKEEPERS,
        "Sunspire Gatekeepers",
        "{3}{W}",
        &["Human", "Soldier"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            control_at_least(ObjectFilter::permanent().subtype("Gate"), 2),
            vec![],
            Effect::create_tokens(token("dgm", token_ids::KNIGHT_2_2_WHITE_VIGILANCE), 1),
        )
        .with_text("When this creature enters, if you control two or more Gates, create a 2/2 white Knight creature token with vigilance."),
    )
}
