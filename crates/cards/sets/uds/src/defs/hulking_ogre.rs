use crate::ids::HULKING_OGRE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Hulking Ogre: This creature can't block.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HULKING_OGRE, "Hulking Ogre", "{2}{R}", &["Ogre"], 3, 3).with_ability(
        Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlock,
        }),
    )
}
