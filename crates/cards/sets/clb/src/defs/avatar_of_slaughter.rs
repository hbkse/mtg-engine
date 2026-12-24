use crate::helpers::*;
use crate::ids::AVATAR_OF_SLAUGHTER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Avatar of Slaughter: All creatures have double strike and attack each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVATAR_OF_SLAUGHTER,
        "Avatar of Slaughter",
        "{6}{R}{R}",
        &["Avatar"],
        8,
        8,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::creature(),
        ability: Box::new(Ability::Keyword(Keyword::DoubleStrike)),
    }))
    .with_ability(restricted(
        ObjectFilter::creature(),
        Restriction::AttacksEachCombatIfAble,
    ))
}
