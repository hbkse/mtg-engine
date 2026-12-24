use crate::helpers::*;
use crate::ids::TRINISPHERE;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Trinisphere: As long as this artifact is untapped, each spell that would cost less than three mana to cast costs three mana to cast. (Additional mana in the cost may be paid with any color of mana or colorless mana. For example, a spell that would cost {1}{B} to cast costs {2}{B} to cast instead.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TRINISPHERE, "Trinisphere", "{3}").with_ability(self_static(
        this_is_untapped(),
        StaticAbility::MinimumTotalMana {
            spells: ObjectFilter::spell(),
            mana: 3,
        },
    ))
}
