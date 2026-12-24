use crate::helpers::*;
use crate::ids::TURTLE_BLIMP;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Turtle Blimp: Flying
// When this Vehicle enters, create a 2/2 red Mutant creature token.
// Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TURTLE_BLIMP, "Turtle Blimp", "{5}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::when_enters(Effect::create_tokens(
                token("tmt", token_ids::MUTANT_2_2_RED),
                1,
            ))
            .with_text("When this Vehicle enters, create a 2/2 red Mutant creature token."),
        )
        .with_ability(Ability::crew(2))
}
