use crate::helpers::*;
use crate::ids::INQUISITIVE_PUPPET;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Inquisitive Puppet: When this creature enters, scry 1.
// Exile this creature: Create a 1/1 white Human creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INQUISITIVE_PUPPET,
        "Inquisitive Puppet",
        "{1}",
        &["Construct"],
        0,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::when_enters(Effect::scry(1)).with_text("When this creature enters, scry 1."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::ExileThis],
            vec![],
            Effect::create_tokens(token("eld", token_ids::HUMAN_1_1_WHITE), 1),
        )
        .with_text("Exile this creature: Create a 1/1 white Human creature token."),
    )
}
