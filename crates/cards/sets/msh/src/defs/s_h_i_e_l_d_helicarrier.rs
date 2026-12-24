use crate::helpers::*;
use crate::ids::S_H_I_E_L_D_HELICARRIER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// S.H.I.E.L.D. Helicarrier: Flying
// When this Vehicle enters, create two 1/1 white Soldier creature tokens.
// Crew 6 (Tap any number of creatures you control with total power 6 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(S_H_I_E_L_D_HELICARRIER, "S.H.I.E.L.D. Helicarrier", "{4}")
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 5)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::when_enters(Effect::create_tokens(
                token("msh", token_ids::SOLDIER_1_1_WHITE),
                2,
            ))
            .with_text("When this Vehicle enters, create two 1/1 white Soldier creature tokens."),
        )
        .with_ability(Ability::crew(6))
}
