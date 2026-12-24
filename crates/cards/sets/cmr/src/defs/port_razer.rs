use crate::helpers::*;
use crate::ids::PORT_RAZER;
use mtg_engine_core::ability::{
    Ability, DamageRecipient, Restriction, StaticAbility, Trigger, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::ObjectFilter;

// Port Razer: Whenever this creature deals combat damage to a player, untap each creature you control. After this phase, there is an additional combat phase.
// This creature can't attack a player it has already attacked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PORT_RAZER, "Port Razer", "{3}{R}{R}", &["Orc", "Pirate"], 4, 4)
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached_self(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::seq(vec![
                    Effect::Untap(Objects::Matching(creatures_you_control())),
                    // Rule 500.8.
                    Effect::additional_combat_phase(),
                ]),
            )
            .with_text("Whenever this creature deals combat damage to a player, untap each creature you control. After this phase, there is an additional combat phase."),
        )
        // Rule 508.1c; ruling: a planeswalker or battle may still be
        // attacked. "You" is the player who would be attacked.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantAttackPlayerUnless(Condition::Not(Box::new(
                Condition::Happened {
                    event: EventFilter::new(EventKind::Attacked)
                        .with(EventPredicate::Object(ObjectFilter::attached_self()))
                        .with(EventPredicate::ObjectAttackedPlayer(PlayerRef::Controller)),
                    window: Window::ThisTurn,
                },
            ))),
        }))
}
