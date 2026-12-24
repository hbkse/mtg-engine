use crate::ids::DEATH_BARON;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Death Baron: Skeletons you control and other Zombies you control get +1/+1 and have deathtouch.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEATH_BARON,
        "Death Baron",
        "{1}{B}{B}",
        &["Zombie", "Wizard"],
        2,
        2,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::permanent().you_control().any_of(vec![
            ObjectFilter::permanent().you_control().subtype("Skeleton"),
            ObjectFilter::permanent()
                .you_control()
                .subtype("Zombie")
                .other(),
        ]),
        1,
        1,
    ))
    .with_ability(Ability::grant(
        ObjectFilter::permanent().you_control().any_of(vec![
            ObjectFilter::permanent().you_control().subtype("Skeleton"),
            ObjectFilter::permanent()
                .you_control()
                .subtype("Zombie")
                .other(),
        ]),
        Deathtouch,
    ))
}
