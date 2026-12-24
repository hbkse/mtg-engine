use crate::helpers::*;
use crate::ids::NOMADS_EN_KOR;
use mtg_engine_core::card::CardDefinition;

// Nomads en-Kor: {0}: The next 1 damage that would be dealt to this creature this turn is dealt to target creature you control instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NOMADS_EN_KOR,
        "Nomads en-Kor",
        "{W}",
        &["Kor", "Nomad", "Soldier"],
        1,
        1,
    )
    .with_ability(en_kor_redirection())
}
