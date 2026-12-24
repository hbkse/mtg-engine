use crate::helpers::*;
use crate::ids::TUYA_BEARCLAW;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Tuya Bearclaw: Whenever Tuya Bearclaw attacks, it gets +X/+X until end of turn, where X is the greatest power among other creatures you control.
pub fn card() -> CardDefinition {
    // Rule 107.1b: X is never less than 0.
    let x = || {
        Amount::at_least_zero(Amount::Aggregate {
            over: Objects::Matching(creatures_you_control().other()),
            what: Aggregate::GreatestPower,
        })
    };
    CardDefinition::creature(TUYA_BEARCLAW, "Tuya Bearclaw", "{1}{R}{G}", &["Human", "Warrior"], 2, 2)
    .legendary()
    .with_ability(
        Ability::when_attacks(Effect::Pump {
            what: Objects::This,
            power: x(),
            toughness: x(),
        })
        .with_text("Whenever Tuya Bearclaw attacks, it gets +X/+X until end of turn, where X is the greatest power among other creatures you control."),
    )
}
