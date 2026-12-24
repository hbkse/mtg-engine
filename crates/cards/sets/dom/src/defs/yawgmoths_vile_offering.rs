use crate::helpers::*;
use crate::ids::YAWGMOTHS_VILE_OFFERING;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Yawgmoth's Vile Offering: (You may cast a legendary sorcery only if you control a legendary creature or planeswalker.)
// Put up to one target creature or planeswalker card from a graveyard onto the battlefield under your control. Destroy up to one target creature or planeswalker. Exile Yawgmoth's Vile Offering.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        YAWGMOTHS_VILE_OFFERING,
        "Yawgmoth's Vile Offering",
        "{4}{B}",
    )
    .legendary()
    .spell(
        vec![
            TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .any_type(&[CardType::Creature, CardType::Planeswalker]),
            )
            .optional(),
            TargetSpec::object(creature_or_planeswalker()).optional(),
        ],
        Effect::seq(vec![
            Effect::put_onto_battlefield(Objects::Target(0)),
            Effect::Destroy(Objects::Target(1)),
            // Rule 608.2n: exiled as it finishes resolving.
            Effect::exile(Objects::This),
        ]),
    )
}
