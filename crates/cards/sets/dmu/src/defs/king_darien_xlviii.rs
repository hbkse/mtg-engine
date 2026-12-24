use crate::helpers::*;
use crate::ids::KING_DARIEN_XLVIII;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// King Darien XLVIII: Other creatures you control get +1/+1.
// {3}{G}{W}: Put a +1/+1 counter on King Darien and create a 1/1 white Soldier creature token.
// Sacrifice King Darien: Creature tokens you control gain hexproof and indestructible until end of turn.
pub fn card() -> CardDefinition {
    let tokens = || Objects::Matching(creatures_you_control().token(true));
    CardDefinition::creature(
        KING_DARIEN_XLVIII,
        "King Darien XLVIII",
        "{1}{G}{W}",
        &["Human", "Soldier"],
        2,
        3,
    )
    .legendary()
    .with_ability(Ability::anthem(creatures_you_control().other(), 1, 1))
    .with_ability(
        Ability::activated(
            vec![mana("{3}{G}{W}")],
            vec![],
            Effect::seq(vec![
                plus_one_counter_on(Objects::This),
                Effect::create_tokens(token("dmu", token_ids::SOLDIER_1_1_WHITE), 1),
            ]),
        )
        .with_text("{3}{G}{W}: Put a +1/+1 counter on King Darien and create a 1/1 white Soldier creature token."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(tokens(), Keyword::Hexproof),
                Effect::gain_keyword(tokens(), Keyword::Indestructible),
            ]),
        )
        .with_text("Sacrifice King Darien: Creature tokens you control gain hexproof and indestructible until end of turn."),
    )
}
