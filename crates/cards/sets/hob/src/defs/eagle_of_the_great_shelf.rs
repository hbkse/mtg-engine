use crate::helpers::*;
use crate::ids::EAGLE_OF_THE_GREAT_SHELF;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Eagle of the Great Shelf: Flying
// Whenever this creature attacks, it gets +1/+1 until end of turn for each other creature you control.
pub fn card() -> CardDefinition {
    let others = count(creatures_you_control().other());
    CardDefinition::creature(
        EAGLE_OF_THE_GREAT_SHELF,
        "Eagle of the Great Shelf",
        "{4}{W}",
        &["Bird", "Soldier"],
        2,
        5,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_attacks(Effect::Pump {
            what: Objects::This,
            power: others.clone(),
            toughness: others,
        })
        .with_text("Whenever this creature attacks, it gets +1/+1 until end of turn for each other creature you control."),
    )
}
