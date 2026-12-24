use crate::ids::ULTRON_MACHINE_OVERLORD;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Ultron, Machine Overlord: Flying
// Other Robots and Constructs you control get +2/+2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ULTRON_MACHINE_OVERLORD,
        "Ultron, Machine Overlord",
        "{5}",
        &["Robot", "Villain"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(Ability::anthem(
        // A Robot or a Construct: one that's both gets the bonus once.
        ObjectFilter::permanent()
            .subtype("Robot")
            .subtype("Construct")
            .you_control()
            .other(),
        2,
        2,
    ))
}
