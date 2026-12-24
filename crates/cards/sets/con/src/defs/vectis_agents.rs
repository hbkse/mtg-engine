use crate::helpers::*;
use crate::ids::VECTIS_AGENTS;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};

// Vectis Agents: {U}{B}: This creature gets -2/-0 until end of turn and can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VECTIS_AGENTS,
        "Vectis Agents",
        "{3}{U}{B}",
        &["Human", "Rogue"],
        4,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{U}{B}")],
            vec![],
            Effect::seq(vec![
                Effect::pump_self(-2, 0),
                Effect::restrict(Objects::This, Restriction::CantBeBlocked),
            ]),
        )
        .with_text(
            "{U}{B}: This creature gets -2/-0 until end of turn and can't be blocked this turn.",
        ),
    )
}
