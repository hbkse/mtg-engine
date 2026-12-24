use crate::ids::SPHINX_OF_NEW_PRAHV;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
// Sphinx of New Prahv: Flying, vigilance
// Spells your opponents cast that target this creature cost {2} more to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPHINX_OF_NEW_PRAHV,
        "Sphinx of New Prahv",
        "{W}{W}{U}{U}",
        &["Sphinx"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(Ability::Static(StaticAbility::TargetingThisCostsMore {
        casters: Who::Opponent,
        amount: 2,
    }))
}
