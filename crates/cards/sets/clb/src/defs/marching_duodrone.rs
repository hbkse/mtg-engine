use crate::helpers::*;
use crate::ids::MARCHING_DUODRONE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Marching Duodrone: Whenever this creature attacks, each player creates a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARCHING_DUODRONE,
        "Marching Duodrone",
        "{2}",
        &["Construct"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::when_attacks(Effect::create_tokens_for(
            PlayerRef::EachPlayer,
            token("clb", token_ids::TREASURE),
            Amount::Fixed(1),
        ))
        .with_text("Whenever this creature attacks, each player creates a Treasure token."),
    )
}
