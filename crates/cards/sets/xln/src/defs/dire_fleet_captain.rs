use crate::helpers::*;
use crate::ids::DIRE_FLEET_CAPTAIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dire Fleet Captain: Whenever this creature attacks, it gets +1/+1 until end of turn for each other attacking Pirate.
pub fn card() -> CardDefinition {
    let pirates = || {
        count(
            ObjectFilter::permanent()
                .attacking()
                .subtype("Pirate")
                .other(),
        )
    };
    CardDefinition::creature(
        DIRE_FLEET_CAPTAIN,
        "Dire Fleet Captain",
        "{B}{R}",
        &["Orc", "Pirate"],
        2,
        2,
    )
    .with_ability(
        Ability::when_attacks(Effect::Pump {
            what: Objects::This,
            power: pirates(),
            toughness: pirates(),
        })
        .with_text("Whenever this creature attacks, it gets +1/+1 until end of turn for each other attacking Pirate."),
    )
}
