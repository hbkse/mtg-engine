use crate::ids::CHASTISE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Chastise: Destroy target attacking creature. You gain life equal to its power.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHASTISE, "Chastise", "{3}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().attacking())],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            // Its power as it last existed on the battlefield (608.2h).
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Power,
                },
            },
        ]),
    )
}
