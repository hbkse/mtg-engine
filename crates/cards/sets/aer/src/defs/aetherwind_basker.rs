use crate::helpers::*;
use crate::ids::AETHERWIND_BASKER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Trample, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Aetherwind Basker: Trample
// Whenever this creature enters or attacks, you get {E} (an energy counter) for each creature you control.
// Pay {E}: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AETHERWIND_BASKER,
        "Aetherwind Basker",
        "{4}{G}{G}{G}",
        &["Lizard"],
        7,
        7,
    )
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::energy(PlayerRef::Controller, count(creatures_you_control())),
        )
        .with_text("Whenever this creature enters or attacks, you get {E} (an energy counter) for each creature you control."),
    )
    .with_ability(
        Ability::activated(vec![Cost::PayEnergy(1)], vec![], Effect::pump_self(1, 1))
            .with_text("Pay {E}: This creature gets +1/+1 until end of turn."),
    )
}
