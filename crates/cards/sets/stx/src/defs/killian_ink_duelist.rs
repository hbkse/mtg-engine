use crate::ids::KILLIAN_INK_DUELIST;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Killian, Ink Duelist: Lifelink
// Menace (This creature can't be blocked except by two or more creatures.)
// Spells you cast that target a creature cost {2} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KILLIAN_INK_DUELIST,
        "Killian, Ink Duelist",
        "{W}{B}",
        &["Human", "Warlock"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Lifelink, Keyword::Menace])
    // Rules 601.2c / 601.2f: judged with the spell's chosen targets.
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().targeting(ObjectFilter::creature()),
        amount: 2,
        per: None,
    }))
}
