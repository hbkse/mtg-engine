use crate::helpers::*;
use crate::ids::SPECTRAL_GRASP;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Spectral Grasp: Enchant creature
// Enchanted creature can't attack you or planeswalkers you control.
// Enchanted creature can't block creatures you control.
pub fn card() -> CardDefinition {
    let enchanted = |restriction| {
        Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction,
        })
    };
    CardDefinition::aura(
        SPECTRAL_GRASP,
        "Spectral Grasp",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(enchanted(Restriction::cant_attack_player_or_planeswalkers(
        Who::You,
    )))
    .with_ability(enchanted(Restriction::CantBlockCreatures(
        creatures_you_control(),
    )))
}
