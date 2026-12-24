use crate::ids::ARCANE_LABORATORY;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Arcane Laboratory: Each player can't cast more than one spell each turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ARCANE_LABORATORY, "Arcane Laboratory", "{2}{U}").with_ability(
        // Rules 601.2i / 101.2: a second spell would be the second or later
        // its caster cast this turn.
        Ability::Static(StaticAbility::CantCast {
            spells: ObjectFilter::spell().nth_or_later_spell_this_turn(2),
            casters: Who::Any,
        }),
    )
}
