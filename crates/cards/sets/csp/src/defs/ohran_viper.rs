use crate::ids::OHRAN_VIPER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Ohran Viper: Whenever this creature deals combat damage to a creature, destroy that creature at end of combat.
// Whenever this creature deals combat damage to a player, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OHRAN_VIPER, "Ohran Viper", "{1}{G}{G}", &["Snake"], 1, 3)
        .with_supertype(Supertype::Snow)
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached_self(),
                    Some(true),
                    DamageRecipient::Creature,
                ),
                vec![],
                Effect::delayed(DelayedAt::EndOfCombat, Effect::Destroy(Objects::Triggering)),
            )
            .with_text("Whenever this creature deals combat damage to a creature, destroy that creature at end of combat."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached_self(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::draw(1)),
                },
            )
            .with_text("Whenever this creature deals combat damage to a player, you may draw a card."),
        )
}
