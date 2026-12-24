use crate::ids::CRUMBLE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Crumble: Destroy target artifact. It can't be regenerated. That artifact's controller gains life equal to its mana value.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CRUMBLE, "Crumble", "{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Artifact),
        )],
        // Rule 608.2h: its controller and mana value as it last existed on
        // the battlefield.
        Effect::seq(vec![
            Effect::destroy_no_regeneration(Objects::Target(0)),
            Effect::GainLife {
                player: PlayerRef::ControllerOfTarget(0),
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::ManaValue,
                },
            },
        ]),
    )
}
