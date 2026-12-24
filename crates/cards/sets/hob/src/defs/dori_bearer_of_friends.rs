use crate::helpers::*;
use crate::ids::DORI_BEARER_OF_FRIENDS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Dori, Bearer of Friends: Trample
// When Dori enters, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DORI_BEARER_OF_FRIENDS,
        "Dori, Bearer of Friends",
        "{2}{R}",
        &["Dwarf", "Warrior"],
        3,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("hob", token_ids::TREASURE), 1))
            .with_text("When Dori enters, create a Treasure token."),
    )
}
