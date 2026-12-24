use crate::helpers::*;
use crate::ids::WARRIOR_EN_KOR;
use mtg_engine_core::card::CardDefinition;

// Warrior en-Kor: {0}: The next 1 damage that would be dealt to this creature this turn is dealt to target creature you control instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WARRIOR_EN_KOR,
        "Warrior en-Kor",
        "{W}{W}",
        &["Kor", "Warrior", "Knight"],
        2,
        2,
    )
    .with_ability(en_kor_redirection())
}
