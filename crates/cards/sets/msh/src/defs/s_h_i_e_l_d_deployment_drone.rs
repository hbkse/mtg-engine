use crate::helpers::*;
use crate::ids::S_H_I_E_L_D_DEPLOYMENT_DRONE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// S.H.I.E.L.D. Deployment Drone: Flying
// When this creature enters, create a 1/1 white Soldier creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        S_H_I_E_L_D_DEPLOYMENT_DRONE,
        "S.H.I.E.L.D. Deployment Drone",
        "{2}{U}",
        &["Robot"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("msh", token_ids::SOLDIER_1_1_WHITE),
            1,
        ))
        .with_text("When this creature enters, create a 1/1 white Soldier creature token."),
    )
}
