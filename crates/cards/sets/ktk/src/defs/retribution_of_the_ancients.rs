use crate::helpers::*;
use crate::ids::RETRIBUTION_OF_THE_ANCIENTS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Retribution of the Ancients: {B}, Remove X +1/+1 counters from among creatures you control: Target creature gets -X/-X until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        RETRIBUTION_OF_THE_ANCIENTS,
        "Retribution of the Ancients",
        "{B}",
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{B}"),
                Cost::remove_counters_from(creatures_you_control(), CounterKind::PlusOnePlusOne, Amount::X),
            ],
            vec![TargetSpec::creature()],
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::Scaled(Box::new(Amount::X), -1),
                toughness: Amount::Scaled(Box::new(Amount::X), -1),
            },
        )
        .with_text("{B}, Remove X +1/+1 counters from among creatures you control: Target creature gets -X/-X until end of turn."),
    )
}
