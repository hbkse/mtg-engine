use crate::helpers::*;
use crate::ids::DEAFENING_SILENCE;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;

// Deafening Silence: Each player can't cast more than one noncreature spell each turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DEAFENING_SILENCE, "Deafening Silence", "{W}").with_ability(
        // Rule 601.2i / 101.2: a noncreature spell that would be the second
        // or later noncreature spell its caster cast this turn.
        Ability::Static(StaticAbility::CantCast {
            spells: noncreature_spell().nth_or_later_among_spells_this_turn(2, noncreature_spell()),
            casters: Who::Any,
        }),
    )
}
