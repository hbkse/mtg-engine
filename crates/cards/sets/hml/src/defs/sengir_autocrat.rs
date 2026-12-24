use crate::helpers::*;
use crate::ids::SENGIR_AUTOCRAT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sengir Autocrat: When this creature enters, create three 0/1 black Serf creature tokens.
// When this creature leaves the battlefield, exile all Serf tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SENGIR_AUTOCRAT,
        "Sengir Autocrat",
        "{3}{B}",
        &["Human"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("5ed", token_ids::SERF), 3))
            .with_text("When this creature enters, create three 0/1 black Serf creature tokens."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            Effect::exile(Objects::Matching(
                ObjectFilter::permanent().subtype("Serf").token(true),
            )),
        )
        .with_text("When this creature leaves the battlefield, exile all Serf tokens."),
    )
}
