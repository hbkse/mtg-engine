use crate::helpers::*;
use crate::ids::STORMCATCH_MENTOR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Stormcatch Mentor: Haste
// Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// Instant and sorcery spells you cast cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORMCATCH_MENTOR,
        "Stormcatch Mentor",
        "{U}{R}",
        &["Otter", "Wizard"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::prowess())
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: instant_or_sorcery_spell(),
        amount: 1,
        per: None,
    }))
}
