use crate::helpers::*;
use crate::ids::ELESH_NORN_GRAND_CENOBITE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Elesh Norn, Grand Cenobite: Vigilance
// Other creatures you control get +2/+2.
// Creatures your opponents control get -2/-2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELESH_NORN_GRAND_CENOBITE,
        "Elesh Norn, Grand Cenobite",
        "{5}{W}{W}",
        &["Phyrexian", "Praetor"],
        4,
        7,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::anthem(creatures_you_control().other(), 2, 2))
    .with_ability(Ability::anthem(opponents_creatures(), -2, -2))
}
