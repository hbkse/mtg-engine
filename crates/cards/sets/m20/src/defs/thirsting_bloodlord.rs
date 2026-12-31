use crate::ids::THIRSTING_BLOODLORD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Thirsting Bloodlord: Other Vampires you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THIRSTING_BLOODLORD,
        "Thirsting Bloodlord",
        "{2}{B}{B}",
        &["Vampire"],
        3,
        3,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .subtype("Vampire")
            .you_control()
            .other(),
        1,
        1,
    ))
}
