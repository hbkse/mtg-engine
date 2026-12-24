use crate::ids::RESTORATION_MAGIC;
use mtg_engine_core::ability::Keyword::{Hexproof, Indestructible};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Restoration Magic: Tiered (Choose one additional cost.)
// • Cure — {0} — Target permanent gains hexproof and indestructible until end of turn.
// • Cura — {1} — Target permanent gains hexproof and indestructible until end of turn. You gain 3 life.
// • Curaga — {3}{W} — Permanents you control gain hexproof and indestructible until end of turn. You gain 6 life.
pub fn card() -> CardDefinition {
    let protect = |what: Objects| {
        vec![
            Effect::gain_keyword(what.clone(), Hexproof),
            Effect::gain_keyword(what, Indestructible),
        ]
    };
    let target = || vec![TargetSpec::object(ObjectFilter::permanent())];
    let yours = Objects::Matching(ObjectFilter::permanent().you_control());
    CardDefinition::instant(RESTORATION_MAGIC, "Restoration Magic", "{W}").tiered(vec![
        ("{0}", target(), Effect::seq(protect(Objects::Target(0)))),
        (
            "{1}",
            target(),
            Effect::seq(
                protect(Objects::Target(0))
                    .into_iter()
                    .chain([Effect::gain_life(3)])
                    .collect(),
            ),
        ),
        (
            "{3}{W}",
            vec![],
            Effect::seq(
                protect(yours)
                    .into_iter()
                    .chain([Effect::gain_life(6)])
                    .collect(),
            ),
        ),
    ])
}
