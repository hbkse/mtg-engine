use crate::ids::WALL_OF_ESSENCE;
use mtg_engine_core::ability::{Ability, Keyword::Defender, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Wall of Essence: Defender (This creature can't attack.)
// Whenever this creature is dealt combat damage, you gain that much life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WALL_OF_ESSENCE,
        "Wall of Essence",
        "{1}{W}",
        &["Wall"],
        0,
        4,
    )
    .with_keywords(&[Defender])
    .with_ability(
        Ability::triggered(
            // Rule 120.2a: combat damage.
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
