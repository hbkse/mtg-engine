use crate::helpers::*;
use crate::ids::CONFISCATION_COUP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Confiscation Coup: Choose target artifact or creature. You get {E}{E}{E}{E} (four energy counters), then you may pay an amount of {E} equal to that permanent's mana value. If you do, gain control of it.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CONFISCATION_COUP, "Confiscation Coup", "{3}{U}{U}").spell(
        vec![TargetSpec::object(artifact_or_creature())],
        Effect::seq(vec![
            Effect::energy(PlayerRef::Controller, 4),
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Energy {
                    amount: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::ManaValue,
                    },
                },
                then: Some(Box::new(Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: false,
                })),
                otherwise: None,
            },
        ]),
    )
}
