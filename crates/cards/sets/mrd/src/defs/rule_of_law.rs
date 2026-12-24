use crate::ids::RULE_OF_LAW;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Rule of Law: Each player can't cast more than one spell each turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RULE_OF_LAW, "Rule of Law", "{2}{W}").with_ability(
        // Rules 601.2i / 101.2: a second spell would be the second or later
        // its caster cast this turn.
        Ability::Static(StaticAbility::CantCast {
            spells: ObjectFilter::spell().nth_or_later_spell_this_turn(2),
            casters: Who::Any,
        }),
    )
}
