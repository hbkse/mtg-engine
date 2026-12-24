use crate::helpers::*;
use crate::ids::Q_CONTINUUM;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType::Green;
use mtg_engine_core::target::TargetSpec;

// Q Continuum: This land enters tapped unless you control two or more other lands.
// When this land enters untapped, choose one —
// • Target creature gets +1/+1 and gains vigilance until end of turn.
// • Surveil 1.
// {T}: Add {G}.
pub fn card() -> CardDefinition {
    trk_outpost(
        Q_CONTINUUM,
        "Q Continuum",
        Green,
        vec![
            (
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::pump(0, 1, 1),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Vigilance),
                ]),
            ),
            (vec![], Effect::surveil(1)),
        ],
    )
}
