use crate::ids::LEGION_LIEUTENANT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Legion Lieutenant: Other Vampires you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEGION_LIEUTENANT,
        "Legion Lieutenant",
        "{W}{B}",
        &["Vampire", "Knight"],
        2,
        2,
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
