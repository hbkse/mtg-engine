use crate::helpers::*;
use crate::ids::BETROTHED_OF_FIRE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Betrothed of Fire: Enchant creature
// Sacrifice an untapped creature: Enchanted creature gets +2/+0 until end of turn.
// Sacrifice enchanted creature: Creatures you control get +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        BETROTHED_OF_FIRE,
        "Betrothed of Fire",
        "{1}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                creatures_you_control().tapped(false),
            )],
            vec![],
            Effect::pump(Objects::Attached, 2, 0),
        )
        .with_text(
            "Sacrifice an untapped creature: Enchanted creature gets +2/+0 until end of turn.",
        ),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::attached().you_control(),
            )],
            vec![],
            pump_all(creatures_you_control(), Amount::Fixed(2)),
        )
        .with_text(
            "Sacrifice enchanted creature: Creatures you control get +2/+0 until end of turn.",
        ),
    )
}
