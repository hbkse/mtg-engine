use crate::ids::TRAPPED_IN_THE_TOWER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Trapped in the Tower: Enchant creature without flying
// Enchanted creature can't attack or block, and its activated abilities can't be activated.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        TRAPPED_IN_THE_TOWER,
        "Trapped in the Tower",
        "{1}{W}",
        ObjectFilter::creature().without_keyword(Keyword::Flying),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttackOrBlock,
    }))
    // Rules 602.5 / 101.2: mana abilities included.
    .with_ability(Ability::Static(StaticAbility::cant_be_activated(
        ObjectFilter::attached(),
    )))
}
