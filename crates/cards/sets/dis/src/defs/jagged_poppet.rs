use crate::helpers::*;
use crate::ids::JAGGED_POPPET;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Jagged Poppet: Whenever this creature is dealt damage, discard that many cards.
// Hellbent — Whenever this creature deals combat damage to a player, if you have no cards in hand, that player discards cards equal to the damage.
pub fn card() -> CardDefinition {
    CardDefinition::creature(JAGGED_POPPET, "Jagged Poppet", "{1}{B}{R}", &["Ogre", "Warrior"], 3, 4)
        .with_ability(
            Ability::triggered(
                // Rule 603.2c: once for all the damage dealt at the same time.
                Trigger::dealt_damage(ObjectFilter::attached_self()),
                vec![],
                Effect::Discard {
                    player: PlayerRef::Controller,
                    count: Some(Amount::EventAmount),
                },
            )
            .with_text("Whenever this creature is dealt damage, discard that many cards."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::deals_damage(
                    ObjectFilter::attached_self(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                hellbent(),
                vec![],
                Effect::Discard {
                    player: PlayerRef::Triggering,
                    count: Some(Amount::EventAmount),
                },
            )
            .with_text("Hellbent — Whenever this creature deals combat damage to a player, if you have no cards in hand, that player discards cards equal to the damage."),
        )
}
