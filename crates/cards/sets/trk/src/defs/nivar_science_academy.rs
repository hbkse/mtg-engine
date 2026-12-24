use crate::helpers::*;
use crate::ids::NIVAR_SCIENCE_ACADEMY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType::Blue;
use mtg_engine_core::target::TargetSpec;

// Ni'Var Science Academy: This land enters tapped unless you control two or more other lands.
// When this land enters untapped, choose one —
// • Target creature gains flying until end of turn.
// • Surveil 1.
// {T}: Add {U}.
pub fn card() -> CardDefinition {
    trk_outpost(
        NIVAR_SCIENCE_ACADEMY,
        "Ni'Var Science Academy",
        Blue,
        vec![
            (
                vec![TargetSpec::creature()],
                Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
            ),
            (vec![], Effect::surveil(1)),
        ],
    )
}
