use crate::ids::DIVINE_OFFERING;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Divine Offering: Destroy target artifact. You gain life equal to its mana value.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DIVINE_OFFERING, "Divine Offering", "{1}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(Artifact),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            // Its mana value as it last existed (608.2h).
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::ManaValue,
                },
            },
        ]),
    )
}
