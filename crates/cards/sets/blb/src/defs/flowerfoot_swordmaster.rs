use crate::helpers::*;
use crate::ids::FLOWERFOOT_SWORDMASTER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Flowerfoot Swordmaster: Offspring {2} (You may pay an additional {2} as you cast this spell. If you do, when this creature enters, create a 1/1 token copy of it.)
// Valiant — Whenever this creature becomes the target of a spell or ability you control for the first time each turn, Mice you control get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLOWERFOOT_SWORDMASTER,
        "Flowerfoot Swordmaster",
        "{W}",
        &["Mouse", "Soldier"],
        1,
        2,
    )
    .offspring("{2}")
    .with_ability(valiant(
        vec![],
        pump_all(
            ObjectFilter::permanent().subtype("Mouse").you_control(),
            Amount::Fixed(1),
        ),
        "Valiant — Whenever this creature becomes the target of a spell or ability you control for the first time each turn, Mice you control get +1/+0 until end of turn.",
    ))
}
