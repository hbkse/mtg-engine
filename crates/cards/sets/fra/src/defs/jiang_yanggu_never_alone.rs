use crate::helpers::*;
use crate::ids::JIANG_YANGGU_NEVER_ALONE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Jiang Yanggu, Never Alone: When Jiang Yanggu enters, create Mowu, a legendary 3/3 green Dog creature token.
// At the beginning of your end step, untap all tokens you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JIANG_YANGGU_NEVER_ALONE,
        "Jiang Yanggu, Never Alone",
        "{3}{G}",
        &["Human", "Druid"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("fra", token_ids::MOWU), 1)).with_text(
            "When Jiang Yanggu enters, create Mowu, a legendary 3/3 green Dog creature token.",
        ),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::Untap(Objects::Matching(
                ObjectFilter::permanent().token(true).you_control(),
            )),
        )
        .with_text("At the beginning of your end step, untap all tokens you control."),
    )
}
