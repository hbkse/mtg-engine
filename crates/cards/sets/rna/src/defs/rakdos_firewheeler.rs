use crate::ids::RAKDOS_FIREWHEELER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Rakdos Firewheeler: When this creature enters, it deals 2 damage to target opponent and 2 damage to up to one target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAKDOS_FIREWHEELER,
        "Rakdos Firewheeler",
        "{B}{B}{R}{R}",
        &["Human", "Rogue"],
        4,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![
                TargetSpec::opponent(),
                TargetSpec::creature_or_planeswalker().optional(),
            ],
            Effect::damage_at_once(Objects::This, vec![(DamageTo::Target(0), Amount::Fixed(2)), (DamageTo::Target(1), Amount::Fixed(2))]),
        )
        .with_text("When this creature enters, it deals 2 damage to target opponent and 2 damage to up to one target creature or planeswalker."),
    )
}
