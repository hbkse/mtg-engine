use crate::helpers::*;
use crate::ids::LANCERS_EN_KOR;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Lancers en-Kor: Trample
// {0}: The next 1 damage that would be dealt to this creature this turn is dealt to target creature you control instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LANCERS_EN_KOR,
        "Lancers en-Kor",
        "{3}{W}{W}",
        &["Kor", "Soldier"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(en_kor_redirection())
}
