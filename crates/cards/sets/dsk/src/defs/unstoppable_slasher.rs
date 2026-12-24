use crate::helpers::*;
use crate::ids::UNSTOPPABLE_SLASHER;
use mtg_engine_core::ability::{Ability, Keyword::Deathtouch, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Unstoppable Slasher: Deathtouch
// Whenever this creature deals combat damage to a player, they lose half their life, rounded up.
// When this creature dies, if it had no counters on it, return it to the battlefield tapped under its owner's control with two stun counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNSTOPPABLE_SLASHER,
        "Unstoppable Slasher",
        "{2}{B}",
        &["Zombie", "Assassin"],
        2,
        3,
    )
    .with_keywords(&[Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::LoseLife {
                player: PlayerRef::Triggering,
                amount: Amount::Half {
                    of: Box::new(Amount::LifeOf(PlayerRef::Triggering)),
                    round_up: true,
                },
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, they lose half their life, rounded up."),
    )
    .with_ability(
        Ability::triggered(
            // Rule 603.10a: "had no counters" is judged as it last existed
            // on the battlefield.
            Trigger::dies(
                ObjectFilter::attached_self()
                    .with(Predicate::Not(Box::new(Predicate::AnyCounter))),
            ),
            vec![],
            Effect::PutOntoBattlefield {
                what: Objects::This,
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: true,
                counters: vec![(stun(), Amount::Fixed(2))],
            },
        )
        .with_text("When this creature dies, if it had no counters on it, return it to the battlefield tapped under its owner's control with two stun counters on it."),
    )
}
