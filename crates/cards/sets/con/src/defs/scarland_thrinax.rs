use crate::helpers::*;
use crate::ids::SCARLAND_THRINAX;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;

// Scarland Thrinax: Sacrifice a creature: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCARLAND_THRINAX,
        "Scarland Thrinax",
        "{B}{R}{G}",
        &["Lizard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(creatures_you_control())],
            vec![],
            put_counters(Objects::This, CounterKind::PlusOnePlusOne, 1),
        )
        .with_text("Sacrifice a creature: Put a +1/+1 counter on this creature."),
    )
}
