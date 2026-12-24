use crate::ids::COPPERCOAT_VANGUARD;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Coppercoat Vanguard: Each other Human you control gets +1/+0 and has ward {1}. (Whenever it becomes the target of a spell or ability an opponent controls, counter it unless that player pays {1}.)
pub fn card() -> CardDefinition {
    let humans = || {
        ObjectFilter::permanent()
            .you_control()
            .other()
            .subtype("Human")
    };
    CardDefinition::creature(
        COPPERCOAT_VANGUARD,
        "Coppercoat Vanguard",
        "{1}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(Ability::anthem(humans(), 1, 0))
    // Rule 613.1f.
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: humans(),
        ability: Box::new(Ability::ward("{1}", 0)),
    }))
}
