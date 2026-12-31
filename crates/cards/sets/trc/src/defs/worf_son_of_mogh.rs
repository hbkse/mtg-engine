use crate::helpers::*;
use crate::ids::WORF_SON_OF_MOGH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Worf, Son of Mogh: Menace
// Other Officers you control get +1/+1.
// Seek out — Whenever you draw your second card each turn, create a 1/1 red Officer creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WORF_SON_OF_MOGH,
        "Worf, Son of Mogh",
        "{1}{R}{W}",
        &["Klingon", "Warrior", "Officer"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(Ability::anthem(
        ObjectFilter::permanent().you_control().subtype("Officer").other(),
        1,
        1,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![],
            Effect::create_tokens(token("trc", token_ids::OFFICER), 1),
        )
        .with_text("Seek out — Whenever you draw your second card each turn, create a 1/1 red Officer creature token."),
    )
}
