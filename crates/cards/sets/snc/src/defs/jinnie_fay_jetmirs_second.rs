use crate::helpers::*;
use crate::ids::JINNIE_FAY_JETMIRS_SECOND;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Jinnie Fay, Jetmir's Second: If you would create one or more tokens, you may instead create that many 2/2 green Cat creature tokens with haste or that many 3/1 green Dog creature tokens with vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JINNIE_FAY_JETMIRS_SECOND,
        "Jinnie Fay, Jetmir's Second",
        "{R/G}{G}{G/W}",
        &["Elf", "Druid"],
        3,
        3,
    )
    .legendary()
    // Rules 614.1a / 616.1: one optional replacement with a choice of two
    // ways, offered in one choice.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::TokensCreated {
            by: Who::Any,
            what: Some(ObjectFilter::permanent().you_own()),
        },
        instead: Instead::Optional(Box::new(Instead::OneOf(vec![
            Instead::CreateTokens(Box::new(token("snc", token_ids::CAT_2_2_GREEN_HASTE))),
            Instead::CreateTokens(Box::new(token("snc", token_ids::DOG_3_1_GREEN))),
        ]))),
    }))
}
