use crate::ids::OGRE_ENFORCER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Ogre Enforcer: This creature can't be destroyed by lethal damage unless lethal damage dealt by a single source is marked on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OGRE_ENFORCER, "Ogre Enforcer", "{3}{R}{R}", &["Ogre"], 4, 4)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::LethalDamageOnlyFromOneSource,
        }))
}
