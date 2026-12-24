use crate::helpers::*;
use crate::ids::COASTLINE_CHIMERA;
use mtg_engine_core::ability::{Ability, Keyword, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Coastline Chimera: Flying
// {1}{W}: This creature can block an additional creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COASTLINE_CHIMERA,
        "Coastline Chimera",
        "{3}{U}",
        &["Chimera"],
        1,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}")],
            vec![],
            Effect::restrict(Objects::This, Restriction::block_additional(1)),
        )
        .with_text("{1}{W}: This creature can block an additional creature this turn."),
    )
}
