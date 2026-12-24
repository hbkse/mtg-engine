use crate::ids::ELDERWOOD_SCION;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Elderwood Scion: Trample, lifelink
// Spells you cast that target this creature cost {2} less to cast.
// Spells your opponents cast that target this creature cost {2} more to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELDERWOOD_SCION,
        "Elderwood Scion",
        "{3}{G}{W}",
        &["Elemental"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Trample, Keyword::Lifelink])
    // Rules 601.2c / 601.2f: judged with the spell's chosen targets.
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().targeting(ObjectFilter::attached_self()),
        amount: 2,
        per: None,
    }))
    .with_ability(Ability::Static(StaticAbility::TargetingThisCostsMore {
        casters: Who::Opponent,
        amount: 2,
    }))
}
