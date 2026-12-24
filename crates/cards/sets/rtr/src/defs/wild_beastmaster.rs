use crate::helpers::*;
use crate::ids::WILD_BEASTMASTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Wild Beastmaster: Whenever this creature attacks, each other creature you control gets +X/+X until end of turn, where X is this creature's power.
pub fn card() -> CardDefinition {
    let x = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Power,
    };
    CardDefinition::creature(
        WILD_BEASTMASTER,
        "Wild Beastmaster",
        "{2}{G}",
        &["Human", "Shaman"],
        1,
        1,
    )
    .with_ability(
        Ability::when_attacks(Effect::Pump {
            what: Objects::Matching(creatures_you_control().other()),
            power: x(),
            toughness: x(),
        })
        .with_text("Whenever this creature attacks, each other creature you control gets +X/+X until end of turn, where X is this creature's power."),
    )
}
