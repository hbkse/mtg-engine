use crate::helpers::*;
use crate::ids::AKROAN_HOPLITE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Akroan Hoplite: Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the number of attacking creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AKROAN_HOPLITE,
        "Akroan Hoplite",
        "{R}{W}",
        &["Human", "Soldier"],
        1,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: count(creatures_you_control().attacking()),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the number of attacking creatures you control."),
    )
}
