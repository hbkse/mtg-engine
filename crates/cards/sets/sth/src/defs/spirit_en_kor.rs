use crate::helpers::*;
use crate::ids::SPIRIT_EN_KOR;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Spirit en-Kor: Flying
// {0}: The next 1 damage that would be dealt to this creature this turn is dealt to target creature you control instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIRIT_EN_KOR,
        "Spirit en-Kor",
        "{3}{W}",
        &["Kor", "Spirit"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(en_kor_redirection())
}
