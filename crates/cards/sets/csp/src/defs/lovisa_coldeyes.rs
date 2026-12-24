use crate::ids::LOVISA_COLDEYES;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Lovisa Coldeyes: Each creature that's a Barbarian, a Warrior, or a Berserker gets +2/+2 and has haste.
pub fn card() -> CardDefinition {
    // Each subtype listed is "at least one of".
    let matching = || {
        ObjectFilter::creature()
            .subtype("Barbarian")
            .subtype("Warrior")
            .subtype("Berserker")
    };
    CardDefinition::creature(
        LOVISA_COLDEYES,
        "Lovisa Coldeyes",
        "{3}{R}{R}",
        &["Human"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::anthem(matching(), 2, 2))
    .with_ability(Ability::grant(matching(), Keyword::Haste))
}
