use crate::ids::BLIGHTNING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Blightning: Blightning deals 3 damage to target player or planeswalker. That player or that planeswalker's controller discards two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BLIGHTNING, "Blightning", "{1}{B}{R}").spell(
        vec![TargetSpec::player_or_planeswalker()],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(3),
            },
            // Exactly one of these names a player: the target itself, or
            // the controller of the targeted planeswalker.
            Effect::Discard {
                player: PlayerRef::Target(0),
                count: Some(Amount::Fixed(2)),
            },
            Effect::Discard {
                player: PlayerRef::ControllerOfTarget(0),
                count: Some(Amount::Fixed(2)),
            },
        ]),
    )
}
