use crate::helpers::*;
use crate::ids::TIBALT_RAKISH_INSTIGATOR;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::ability::{StaticAbility, Who};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Tibalt, Rakish Instigator: Your opponents can't gain life.
// −2: Create a 1/1 red Devil creature token with "When this token dies, it deals 1 damage to any target."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        TIBALT_RAKISH_INSTIGATOR,
        "Tibalt, Rakish Instigator",
        "{2}{R}",
        "Tibalt",
        5,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::cant_gain_life(
        Who::Opponent,
    )))
    .with_ability(
        Ability::loyalty(
            -2,
            vec![],
            Effect::create_tokens(token("war", token_ids::DEVIL), 1),
        )
        .with_text("−2: Create a 1/1 red Devil creature token with \"When this token dies, it deals 1 damage to any target.\""),
    )
}
