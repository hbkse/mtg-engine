use crate::ids::TRAUMATIC_CRITIQUE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Traumatic Critique: Traumatic Critique deals X damage to any target. Draw two cards, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TRAUMATIC_CRITIQUE, "Traumatic Critique", "{X}{U}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            },
            Effect::draw(2),
            Effect::Discard {
                player: PlayerRef::Controller,
                count: Some(Amount::Fixed(1)),
            },
        ]),
    )
}
