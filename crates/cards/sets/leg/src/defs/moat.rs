use crate::ids::MOAT;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Moat: Creatures without flying can't attack.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MOAT, "Moat", "{2}{W}{W}").with_ability(Ability::Static(
        StaticAbility::Restriction {
            filter: ObjectFilter::creature().without_keyword(Keyword::Flying),
            restriction: Restriction::CantAttack,
        },
    ))
}
