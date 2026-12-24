use crate::helpers::*;
use crate::ids::MITE_OVERSEER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};

// Mite Overseer: First strike
// During your turn, creature tokens you control get +1/+0 and have first strike.
// {3}{W/P}: Create a 1/1 colorless Phyrexian Mite artifact creature token with toxic 1 and "This token can't block." (Players dealt combat damage by it also get a poison counter. {W/P} can be paid with either {W} or 2 life.)
pub fn card() -> CardDefinition {
    let tokens = || creatures_you_control().token(true);
    CardDefinition::creature(
        MITE_OVERSEER,
        "Mite Overseer",
        "{3}{W}",
        &["Phyrexian", "Soldier"],
        4,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(self_static(
        Condition::YourTurn,
        StaticAbility::ModifyPowerToughness {
            filter: tokens(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_ability(self_static(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: tokens(),
            ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
        },
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{3}{W/P}")],
            vec![],
            Effect::create_tokens(token("one", token_ids::PHYREXIAN_MITE), 1),
        )
        .with_text("{3}{W/P}: Create a 1/1 colorless Phyrexian Mite artifact creature token with toxic 1 and \"This token can't block.\""),
    )
}
