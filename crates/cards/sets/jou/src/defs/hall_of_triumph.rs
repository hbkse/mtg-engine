use crate::helpers::*;
use crate::ids::HALL_OF_TRIUMPH;
use mtg_engine_core::ability::{Ability, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;

// Hall of Triumph: As Hall of Triumph enters, choose a color.
// Creatures you control of the chosen color get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HALL_OF_TRIUMPH, "Hall of Triumph", "{3}")
        .legendary()
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        .with_ability(Ability::anthem(
            creatures_you_control().chosen_color(),
            1,
            1,
        ))
}
