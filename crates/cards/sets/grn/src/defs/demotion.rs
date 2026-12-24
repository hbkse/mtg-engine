use crate::ids::DEMOTION;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Demotion: Enchant creature
// Enchanted creature can't block, and its activated abilities can't be activated.
pub fn card() -> CardDefinition {
    CardDefinition::aura(DEMOTION, "Demotion", "{W}", ObjectFilter::creature())
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::CantBlock,
        }))
        // Mana abilities included (rule 602.5).
        .with_ability(Ability::Static(StaticAbility::cant_be_activated(
            ObjectFilter::attached(),
        )))
}
