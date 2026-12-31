use crate::helpers::*;
use crate::ids::BISHOP_OF_WINGS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Bishop of Wings: Whenever an Angel you control enters, you gain 4 life.
// Whenever an Angel you control dies, create a 1/1 white Spirit creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BISHOP_OF_WINGS,
        "Bishop of Wings",
        "{W}{W}",
        &["Human", "Cleric"],
        1,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().you_control().subtype("Angel")),
            vec![],
            Effect::gain_life(4),
        )
        .with_text("Whenever an Angel you control enters, you gain 4 life."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::permanent().you_control().subtype("Angel")),
            vec![],
            Effect::create_tokens(token("m20", token_ids::SPIRIT_1_1_WHITE_FLYING), 1),
        )
        .with_text("Whenever an Angel you control dies, create a 1/1 white Spirit creature token with flying."),
    )
}
