use crate::helpers::*;
use crate::ids::LONG_BODIED_GREY_DOG;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword::{Flash, Reach};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Long-Bodied Grey Dog: Flash
// Reach
// When this creature enters, create a tapped Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LONG_BODIED_GREY_DOG,
        "Long-Bodied Grey Dog",
        "{3}",
        &["Dog"],
        2,
        2,
    )
    .with_keywords(&[Flash, Reach])
    .with_ability(
        Ability::when_enters(Effect::CreateTokens {
            player: PlayerRef::Controller,
            token: Box::new(token("hob", token_ids::TREASURE)),
            count: Amount::Fixed(1),
            tapped: true,
            counters: vec![],
            attached_to: None,
        })
        .with_text("When this creature enters, create a tapped Treasure token."),
    )
}
