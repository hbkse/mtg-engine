use crate::helpers::*;
use crate::ids::GADDOCK_TEEG;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Gaddock Teeg: Noncreature spells with mana value 4 or greater can't be cast.
// Noncreature spells with {X} in their mana costs can't be cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GADDOCK_TEEG,
        "Gaddock Teeg",
        "{G}{W}",
        &["Kithkin", "Advisor"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::CantBeCast {
        spells: noncreature_spell().min_mana_value(4),
    }))
    .with_ability(Ability::Static(StaticAbility::CantBeCast {
        spells: noncreature_spell().x_in_mana_cost(),
    }))
}
