use crate::helpers::*;
use crate::ids::MERCHANT_OF_TRUTH;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Merchant of Truth: Flying
// Whenever a nontoken creature you control dies, investigate.
// Clues you control have exalted. (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn for each instance of exalted among permanents you control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERCHANT_OF_TRUTH,
        "Merchant of Truth",
        "{2}{W}{W}",
        &["Angel", "Detective"],
        2,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control().token(false)),
            vec![],
            Effect::investigate(),
        )
        .with_text("Whenever a nontoken creature you control dies, investigate."),
    )
    .with_ability(have(
        ObjectFilter::permanent().subtype("Clue").you_control(),
        Ability::exalted(),
    ))
}
