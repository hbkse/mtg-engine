use crate::ids::VINE_KAMI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Vine Kami: Menace (This creature can't be blocked except by two or more creatures.)
// Soulshift 6 (When this creature dies, you may return target Spirit card with mana value 6 or less from your graveyard to your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(VINE_KAMI, "Vine Kami", "{6}{G}", &["Spirit"], 4, 4)
        .with_keywords(&[Keyword::Menace])
        .with_ability(Ability::soulshift(6))
}
