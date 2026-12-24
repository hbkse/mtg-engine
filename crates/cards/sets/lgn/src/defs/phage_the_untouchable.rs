use crate::ids::PHAGE_THE_UNTOUCHABLE;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Phage the Untouchable: When Phage enters, if you didn't cast it from your hand, you lose the game.
// Whenever Phage deals combat damage to a creature, destroy that creature. It can't be regenerated.
// Whenever Phage deals combat damage to a player, that player loses the game.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHAGE_THE_UNTOUCHABLE,
        "Phage the Untouchable",
        "{3}{B}{B}{B}{B}",
        &["Avatar", "Minion"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        // Rule 603.4: an intervening "if"; 601.2a: cast from your hand.
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Not(Box::new(Condition::CastFromHand)),
            vec![],
            Effect::LoseGame {
                player: PlayerRef::Controller,
            },
        )
        .with_text("When Phage enters, if you didn't cast it from your hand, you lose the game."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                Some(true),
                DamageRecipient::Creature,
            ),
            vec![],
            Effect::destroy_no_regeneration(Objects::Triggering),
        )
        .with_text("Whenever Phage deals combat damage to a creature, destroy that creature. It can't be regenerated."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::LoseGame {
                player: PlayerRef::Triggering,
            },
        )
        .with_text("Whenever Phage deals combat damage to a player, that player loses the game."),
    )
}
