use crate::helpers::*;
use crate::ids::OBELISK_OF_URD;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Keyword::Convoke};
use mtg_engine_core::card::CardDefinition;

// Obelisk of Urd: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// As this artifact enters, choose a creature type.
// Creatures you control of the chosen type get +2/+2.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(OBELISK_OF_URD, "Obelisk of Urd", "{6}")
        .with_keywords(&[Convoke])
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(Ability::anthem(creatures_you_control().chosen_type(), 2, 2))
}
