use crate::helpers::*;
use crate::ids::KARNS_TEMPORAL_SUNDERING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Karn's Temporal Sundering: (You may cast a legendary sorcery only if you control a legendary creature or planeswalker.)
// Target player takes an extra turn after this one. Return up to one target nonland permanent to its owner's hand. Exile Karn's Temporal Sundering.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        KARNS_TEMPORAL_SUNDERING,
        "Karn's Temporal Sundering",
        "{4}{U}{U}",
    )
    .legendary()
    .spell(
        vec![
            TargetSpec::player(),
            TargetSpec::object(nonland_permanent()).optional(),
        ],
        Effect::seq(vec![
            Effect::ExtraTurn {
                player: PlayerRef::Target(0),
                rules: vec![],
            },
            Effect::ReturnToHand(Objects::Target(1)),
            // Rule 608.2n: exiled as it finishes resolving.
            Effect::exile(Objects::This),
        ]),
    )
}
