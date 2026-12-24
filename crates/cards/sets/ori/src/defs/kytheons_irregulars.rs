use crate::helpers::*;
use crate::ids::KYTHEONS_IRREGULARS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Kytheon's Irregulars: Renown 1 (When this creature deals combat damage to a player, if it isn't renowned, put a +1/+1 counter on it and it becomes renowned.)
// {W}{W}: Tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KYTHEONS_IRREGULARS,
        "Kytheon's Irregulars",
        "{2}{W}{W}",
        &["Human", "Soldier"],
        4,
        3,
    )
    .with_ability(Ability::renown(1))
    .with_ability(
        Ability::activated(
            vec![mana("{W}{W}")],
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{W}{W}: Tap target creature."),
    )
}
