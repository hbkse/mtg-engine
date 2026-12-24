use crate::ids::BOREAL_ELEMENTAL;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;

// Boreal Elemental: Flying
// Spells your opponents cast that target this creature cost {2} more to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOREAL_ELEMENTAL,
        "Boreal Elemental",
        "{4}{U}",
        &["Elemental"],
        3,
        4,
    )
    .with_keywords(&[Flying])
    // Rule 601.2f, judged with the chosen targets.
    .with_ability(Ability::Static(StaticAbility::TargetingThisCostsMore {
        casters: Who::Opponent,
        amount: 2,
    }))
}
