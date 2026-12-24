use crate::helpers::*;
use crate::ids::HYDRA_OMNIVORE;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Hydra Omnivore: Whenever this creature deals combat damage to an opponent, it deals that much damage to each other opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HYDRA_OMNIVORE, "Hydra Omnivore", "{4}{G}{G}", &["Hydra"], 8, 8).with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                Some(true),
                DamageRecipient::Player(Who::Opponent),
            ),
            vec![],
            // "Each other opponent": every opponent but the one it damaged,
            // so none in a two-player game.
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::when(
                    Condition::Not(Box::new(Condition::SamePlayer(
                        PlayerRef::ThatPlayer,
                        PlayerRef::Triggering,
                    ))),
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::ThatPlayer),
                        amount: Amount::EventAmount,
                    },
                )),
            },
        )
        .with_text("Whenever this creature deals combat damage to an opponent, it deals that much damage to each other opponent."),
    )
}
