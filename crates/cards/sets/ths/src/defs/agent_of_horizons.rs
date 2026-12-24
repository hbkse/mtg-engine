use crate::helpers::*;
use crate::ids::AGENT_OF_HORIZONS;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Agent of Horizons: {2}{U}: This creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AGENT_OF_HORIZONS,
        "Agent of Horizons",
        "{2}{G}",
        &["Human", "Rogue"],
        3,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}")],
            vec![],
            Effect::restrict(Objects::This, Restriction::CantBeBlocked),
        )
        .with_text("{2}{U}: This creature can't be blocked this turn."),
    )
}
