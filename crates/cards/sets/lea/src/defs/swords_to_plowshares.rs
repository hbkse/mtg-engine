use crate::ids::SWORDS_TO_PLOWSHARES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::TargetSpec;

// Swords to Plowshares: Exile target creature. Its controller gains life equal to its power.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SWORDS_TO_PLOWSHARES, "Swords to Plowshares", "{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            // Its controller and power as it last existed (608.2h).
            Effect::GainLife {
                player: PlayerRef::ControllerOfTarget(0),
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Power,
                },
            },
        ]),
    )
}
