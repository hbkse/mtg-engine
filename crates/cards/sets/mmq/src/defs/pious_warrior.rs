use crate::ids::PIOUS_WARRIOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Pious Warrior: Whenever this creature is dealt combat damage, you gain that much life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PIOUS_WARRIOR,
        "Pious Warrior",
        "{3}{W}",
        &["Human", "Rebel", "Warrior"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            // Rule 603.2c: once for all the damage dealt at one time.
            Trigger::On(
                EventFilter::new(EventKind::RecipientDealtDamage)
                    .object(ObjectFilter::attached_self())
                    .with(EventPredicate::Combat(true)),
            ),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever this creature is dealt combat damage, you gain that much life."),
    )
}
