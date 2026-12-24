use crate::helpers::*;
use crate::ids::AEGIS_OF_THE_MEEK;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aegis of the Meek: {1}, {T}: Target 1/1 creature gets +1/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(AEGIS_OF_THE_MEEK, "Aegis of the Meek", "{3}").with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .min_power(1)
                    .max_power(1)
                    .min_toughness(1)
                    .max_toughness(1),
            )],
            Effect::pump(Objects::Target(0), 1, 2),
        )
        .with_text("{1}, {T}: Target 1/1 creature gets +1/+2 until end of turn."),
    )
}
