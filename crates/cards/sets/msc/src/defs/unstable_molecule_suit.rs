use crate::helpers::*;
use crate::ids::UNSTABLE_MOLECULE_SUIT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Unstable Molecule Suit: Equipped creature gets +2/+2 and has indestructible.
// Equip commander {2}
// Equip {4}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(UNSTABLE_MOLECULE_SUIT, "Unstable Molecule Suit", "{3}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
        .with_ability(Ability::grant(
            ObjectFilter::attached(),
            Keyword::Indestructible,
        ))
        // Rule 903.3: any commander you control; outside a Commander game
        // there is none.
        .with_ability(Ability::EquipQuality {
            cost: cost("{2}"),
            filter: ObjectFilter::creature().commander(),
        })
        .with_ability(Ability::equip("{4}"))
}
