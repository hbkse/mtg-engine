use crate::helpers::*;
use crate::ids::NIGHTSCAPE_MASTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Nightscape Master: {U}{U}, {T}: Return target creature to its owner's hand.
// {R}{R}, {T}: This creature deals 2 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIGHTSCAPE_MASTER,
        "Nightscape Master",
        "{2}{B}{B}",
        &["Zombie", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}{U}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("{U}{U}, {T}: Return target creature to its owner's hand."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}{R}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::damage(2, 0),
        )
        .with_text("{R}{R}, {T}: This creature deals 2 damage to target creature."),
    )
}
