use crate::helpers::*;
use crate::ids::DIMIR_KEYRUNE;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType::*;

// Dimir Keyrune: {T}: Add {U} or {B}.
// {U}{B}: This artifact becomes a 2/2 blue and black Horror artifact creature until end of turn and can't be blocked this turn.
pub fn card() -> CardDefinition {
    keyrune(
        DIMIR_KEYRUNE,
        "Dimir Keyrune",
        [Blue, Black],
        "{U}{B}",
        ("Horror", 2, 2),
        vec![],
        vec![Effect::restrict(Objects::This, Restriction::CantBeBlocked)],
        "{U}{B}: This artifact becomes a 2/2 blue and black Horror artifact creature until end of turn and can't be blocked this turn.",
    )
}
