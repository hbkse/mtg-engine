use crate::helpers::*;
use crate::ids::FRILLED_SEA_SERPENT;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Frilled Sea Serpent: {5}{U}{U}: This creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FRILLED_SEA_SERPENT,
        "Frilled Sea Serpent",
        "{4}{U}{U}",
        &["Serpent"],
        4,
        6,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{5}{U}{U}")],
            vec![],
            Effect::restrict(Objects::This, Restriction::CantBeBlocked),
        )
        .with_text("{5}{U}{U}: This creature can't be blocked this turn."),
    )
}
