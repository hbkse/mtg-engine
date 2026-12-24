use crate::ids::BONE_PICKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Bone Picker: This spell costs {3} less to cast if a creature died this turn.
// Flying, deathtouch
pub fn card() -> CardDefinition {
    CardDefinition::creature(BONE_PICKER, "Bone Picker", "{3}{B}", &["Bird"], 3, 2)
        // Rule 118.7a.
        .with_ability(Ability::CostsLessBy(Amount::IfElse {
            condition: Box::new(Condition::creature_died_this_turn()),
            then: Box::new(Amount::Fixed(3)),
            otherwise: Box::new(Amount::Fixed(0)),
        }))
        .with_keywords(&[Keyword::Flying, Keyword::Deathtouch])
}
