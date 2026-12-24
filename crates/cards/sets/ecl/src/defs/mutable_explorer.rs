use crate::helpers::*;
use crate::ids::MUTABLE_EXPLORER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Changeling};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Mutable Explorer: Changeling (This card is every creature type.)
// When this creature enters, create a tapped Mutavault token. (It's a land with "{T}: Add {C}" and "{1}: This token becomes a 2/2 creature with all creature types until end of turn. It's still a land.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MUTABLE_EXPLORER,
        "Mutable Explorer",
        "{2}{G}",
        &["Shapeshifter"],
        1,
        1,
    )
    .with_keywords(&[Changeling])
    .with_ability(
        // Rule 110.5b: the token is created tapped.
        Ability::when_enters(Effect::CreateTokens {
            player: PlayerRef::Controller,
            token: Box::new(token("ecl", token_ids::MUTAVAULT)),
            count: Amount::Fixed(1),
            tapped: true,
            counters: vec![],
            attached_to: None,
        })
        .with_text("When this creature enters, create a tapped Mutavault token."),
    )
}
