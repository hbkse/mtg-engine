use crate::ids::SQUIRREL_SOVEREIGN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Squirrel Sovereign: Other Squirrels you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SQUIRREL_SOVEREIGN,
        "Squirrel Sovereign",
        "{1}{G}",
        &["Squirrel", "Noble"],
        2,
        2,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .subtype("Squirrel")
            .you_control()
            .other(),
        1,
        1,
    ))
}
