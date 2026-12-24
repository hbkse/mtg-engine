use crate::ids::EIDOLON_OF_RHETORIC;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Eidolon of Rhetoric: Each player can't cast more than one spell each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EIDOLON_OF_RHETORIC,
        "Eidolon of Rhetoric",
        "{2}{W}",
        &["Spirit"],
        1,
        4,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        // Rules 601.2i / 101.2: a second spell would be the second or later
        // its caster cast this turn.
        Ability::Static(StaticAbility::CantCast {
            spells: ObjectFilter::spell().nth_or_later_spell_this_turn(2),
            casters: Who::Any,
        }),
    )
}
