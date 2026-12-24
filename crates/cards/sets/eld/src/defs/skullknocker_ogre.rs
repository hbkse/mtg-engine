use crate::ids::SKULLKNOCKER_OGRE;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Skullknocker Ogre: Whenever this creature deals damage to an opponent, that player discards a card at random. If the player does, they draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SKULLKNOCKER_OGRE, "Skullknocker Ogre", "{3}{R}", &["Ogre"], 4, 3)
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached_self(),
                    None,
                    DamageRecipient::Player(Who::Opponent),
                ),
                vec![],
                Effect::seq(vec![
                    Effect::DiscardAtRandom {
                        player: PlayerRef::Triggering,
                        count: Amount::Fixed(1),
                    }.named("discarded"),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("discarded"),
                            n: 1,
                        },
                        Effect::DrawCards {
                            player: PlayerRef::Triggering,
                            count: Amount::Fixed(1),
                        },
                    ),
                ]),
            )
            .with_text("Whenever this creature deals damage to an opponent, that player discards a card at random. If the player does, they draw a card."),
        )
}
