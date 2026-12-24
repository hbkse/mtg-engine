use crate::ids::GRISLY_SPECTACLE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Grisly Spectacle: Destroy target nonartifact creature. Its controller mills cards equal to that creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GRISLY_SPECTACLE, "Grisly Spectacle", "{2}{B}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().not_type(CardType::Artifact),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            // Its power as it last existed on the battlefield.
            Effect::Mill {
                player: PlayerRef::ControllerOfTarget(0),
                count: Amount::at_least_zero(Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Power,
                }),
            },
        ]),
    )
}
