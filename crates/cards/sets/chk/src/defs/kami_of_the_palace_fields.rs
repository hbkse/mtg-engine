use crate::ids::KAMI_OF_THE_PALACE_FIELDS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Kami of the Palace Fields: Flying, first strike
// Soulshift 5 (When this creature dies, you may return target Spirit card with mana value 5 or less from your graveyard to your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAMI_OF_THE_PALACE_FIELDS,
        "Kami of the Palace Fields",
        "{5}{W}",
        &["Spirit"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flying, Keyword::FirstStrike])
    .with_ability(Ability::soulshift(5))
}
