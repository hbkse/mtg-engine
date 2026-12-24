use crate::ids::PROTECTIVE_BUBBLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Protective Bubble: Enchant creature
// Enchanted creature can't be blocked and has shroud. (It can't be the target of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        PROTECTIVE_BUBBLE,
        "Protective Bubble",
        "{3}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantBeBlocked,
    }))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::Keyword(Keyword::Shroud)),
    }))
}
