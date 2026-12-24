use crate::helpers::*;
use crate::ids::PARHELION_II;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Parhelion II: Flying, first strike, vigilance
// Whenever Parhelion II attacks, create two 4/4 white Angel creature tokens with flying and vigilance that are attacking.
// Crew 4 (Tap any number of creatures you control with total power 4 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PARHELION_II, "Parhelion II", "{6}{W}{W}")
        .legendary()
        .with_subtypes(&["Vehicle"])
        .with_pt(5, 5)
        .with_keywords(&[Keyword::Flying, Keyword::FirstStrike, Keyword::Vigilance])
        .with_ability(
            Ability::when_attacks(Effect::seq(vec![
                Effect::create_tokens(
                    token("war", token_ids::ANGEL_4_4_WHITE_FLYING_VIGILANCE),
                    2,
                ).named("created"),
                // Rule 508.4: they enter attacking.
                Effect::PutIntoCombatAttacking(Objects::named("created")),
            ]))
            .with_text("Whenever Parhelion II attacks, create two 4/4 white Angel creature tokens with flying and vigilance that are attacking."),
        )
        .with_ability(Ability::crew(4))
}
