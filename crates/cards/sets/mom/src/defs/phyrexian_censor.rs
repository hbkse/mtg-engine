use crate::ids::PHYREXIAN_CENSOR;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Phyrexian Censor: Each player can't cast more than one non-Phyrexian spell each turn.
// Non-Phyrexian creatures enter tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHYREXIAN_CENSOR,
        "Phyrexian Censor",
        "{2}{W}",
        &["Phyrexian", "Wizard"],
        3,
        3,
    )
    // Rules 601.2i / 101.2: a second or later non-Phyrexian spell the
    // caster casts this turn (ruling: every non-Phyrexian spell counts,
    // countered ones too).
    .with_ability(Ability::Static(StaticAbility::CantCast {
        spells: ObjectFilter::spell()
            .not_subtype("Phyrexian")
            .nth_or_later_among_spells_this_turn(2, ObjectFilter::spell().not_subtype("Phyrexian")),
        casters: Who::Any,
    }))
    .with_ability(Ability::Static(StaticAbility::EntersTapped {
        filter: ObjectFilter::creature().not_subtype("Phyrexian"),
    }))
}
