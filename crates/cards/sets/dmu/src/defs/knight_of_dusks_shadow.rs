use crate::helpers::*;
use crate::ids::KNIGHT_OF_DUSKS_SHADOW;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Knight of Dusk's Shadow: Menace (This creature can't be blocked except by two or more creatures.)
// Your opponents can't gain life.
// {1}{B}: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNIGHT_OF_DUSKS_SHADOW,
        "Knight of Dusk's Shadow",
        "{1}{B}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_keywords(&[Menace])
    .with_ability(Ability::Static(StaticAbility::cant_gain_life(
        Who::Opponent,
    )))
    .with_ability(
        Ability::activated(vec![mana("{1}{B}")], vec![], Effect::pump_self(1, 1))
            .with_text("{1}{B}: This creature gets +1/+1 until end of turn."),
    )
}
