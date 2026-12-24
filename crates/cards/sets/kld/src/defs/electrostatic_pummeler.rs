use crate::ids::ELECTROSTATIC_PUMMELER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Electrostatic Pummeler: When this creature enters, you get {E}{E}{E} (three energy counters).
// Pay {E}{E}{E}: This creature gets +X/+X until end of turn, where X is its power.
pub fn card() -> CardDefinition {
    let power = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Power,
    };
    CardDefinition::creature(
        ELECTROSTATIC_PUMMELER,
        "Electrostatic Pummeler",
        "{3}",
        &["Construct"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::when_enters(Effect::energy(PlayerRef::Controller, 3))
            .with_text("When this creature enters, you get {E}{E}{E} (three energy counters)."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::PayEnergy(3)],
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: power(),
                toughness: power(),
            },
        )
        .with_text(
            "Pay {E}{E}{E}: This creature gets +X/+X until end of turn, where X is its power.",
        ),
    )
}
