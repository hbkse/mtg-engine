use crate::helpers::*;
use crate::ids::PRAVA_OF_THE_STEEL_LEGION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};

// Prava of the Steel Legion: During your turn, creature tokens you control get +1/+4.
// {3}{W}: Create a 1/1 white Soldier creature token.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRAVA_OF_THE_STEEL_LEGION,
        "Prava of the Steel Legion",
        "{2}{W}",
        &["Cat", "Soldier"],
        1,
        4,
    )
    .legendary()
    .with_keywords(&[mtg_engine_core::ability::Keyword::Partner])
    .with_ability(self_static(
        Condition::YourTurn,
        StaticAbility::ModifyPowerToughness {
            filter: creatures_you_control().token(true),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(4),
        },
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{3}{W}")],
            vec![],
            Effect::create_tokens(token("cmr", token_ids::SOLDIER_1_1_WHITE), 1),
        )
        .with_text("{3}{W}: Create a 1/1 white Soldier creature token."),
    )
}
