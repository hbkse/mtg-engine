use crate::helpers::*;
use crate::ids::MANTLE_OF_TIDES;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mantle of Tides: Equipped creature gets +1/+2.
// Whenever you draw your second card each turn, attach this Equipment to target creature you control.
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(MANTLE_OF_TIDES, "Mantle of Tides", "{U}", "{3}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 2))
        .with_ability(
            Ability::triggered(
                Trigger::draws(Who::You, Some(2)),
                vec![TargetSpec::object(creatures_you_control())],
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::Target(0),
                },
            )
            .with_text("Whenever you draw your second card each turn, attach this Equipment to target creature you control."),
        )
}
