use crate::helpers::*;
use crate::ids::DRANAS_SILENCER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Drana's Silencer: When this creature enters, target creature an opponent controls gets -X/-X until end of turn, where X is the number of creatures in your party.
pub fn card() -> CardDefinition {
    let minus = || Amount::Scaled(Box::new(party_size()), -1);
    CardDefinition::creature(
        DRANAS_SILENCER,
        "Drana's Silencer",
        "{5}{B}",
        &["Vampire", "Rogue"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::Pump {
                what: Objects::Target(0),
                power: minus(),
                toughness: minus(),
            },
        )
        .with_text("When this creature enters, target creature an opponent controls gets -X/-X until end of turn, where X is the number of creatures in your party."),
    )
}
