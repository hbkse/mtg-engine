use crate::ids::HUNTED_GHOUL;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Hunted Ghoul: This creature can't block Humans.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HUNTED_GHOUL, "Hunted Ghoul", "{B}", &["Zombie"], 1, 2).with_ability(
        Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlockCreatures(
                ObjectFilter::permanent().subtype("Human"),
            ),
        }),
    )
}
