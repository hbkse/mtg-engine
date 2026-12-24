use crate::helpers::*;
use crate::ids::BOLT_HOUND;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Bolt Hound: Haste (This creature can attack and {T} as soon as it comes under your control.)
// Whenever this creature attacks, other creatures you control get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOLT_HOUND,
        "Bolt Hound",
        "{2}{R}",
        &["Elemental", "Dog"],
        2,
        2,
    )
    .with_keywords(&[Haste])
    .with_ability(
        Ability::when_attacks(pump_all(creatures_you_control().other(), Amount::Fixed(1)))
            .with_text("Whenever this creature attacks, other creatures you control get +1/+0 until end of turn."),
    )
}
