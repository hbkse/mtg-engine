use crate::helpers::*;
use crate::ids::ASHIOKS_SKULKER;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Ashiok's Skulker: {3}{U}: This creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ASHIOKS_SKULKER,
        "Ashiok's Skulker",
        "{4}{U}",
        &["Nightmare"],
        3,
        5,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{U}")],
            vec![],
            Effect::restrict(Objects::This, Restriction::CantBeBlocked),
        )
        .with_text("{3}{U}: This creature can't be blocked this turn."),
    )
}
