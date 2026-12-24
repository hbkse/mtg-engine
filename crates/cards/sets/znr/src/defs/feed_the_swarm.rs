use crate::ids::FEED_THE_SWARM;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Feed the Swarm: Destroy target creature or enchantment an opponent controls. You lose life equal to that permanent's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FEED_THE_SWARM, "Feed the Swarm", "{1}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent()
                .any_type(&[Creature, Enchantment])
                .opponent_controls(),
        )],
        Effect::seq(vec![
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::ManaValue,
                },
            },
            Effect::Destroy(Objects::Target(0)),
        ]),
    )
}
