use crate::helpers::*;
use crate::ids::RAKDOSS_RETURN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, TargetFilter, TargetSpec};

// Rakdos's Return: Rakdos's Return deals X damage to target opponent or planeswalker. That player or that planeswalker's controller discards X cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RAKDOSS_RETURN, "Rakdos's Return", "{X}{B}{R}").spell(
        vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
            TargetFilter::Player(ControllerFilter::Opponent),
            TargetFilter::Object(planeswalker()),
        ]))],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            },
            // Exactly one of these names a player: the target itself, or
            // the controller of the targeted planeswalker.
            Effect::Discard {
                player: PlayerRef::Target(0),
                count: Some(Amount::X),
            },
            Effect::Discard {
                player: PlayerRef::ControllerOfTarget(0),
                count: Some(Amount::X),
            },
        ]),
    )
}
