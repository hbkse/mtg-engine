use crate::helpers::*;
use crate::ids::BIOMATHEMATICIAN;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Biomathematician: When this creature enters, create a 0/0 green and blue Fractal creature token. Put a +1/+1 counter on each Fractal you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BIOMATHEMATICIAN,
        "Biomathematician",
        "{1}{G}{U}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::create_tokens(token("stx", token_ids::FRACTAL), 1),
            plus_one(
                Objects::Matching(ObjectFilter::permanent().subtype("Fractal").you_control()),
                1,
            ),
        ]))
        .with_text("When this creature enters, create a 0/0 green and blue Fractal creature token. Put a +1/+1 counter on each Fractal you control."),
    )
}
