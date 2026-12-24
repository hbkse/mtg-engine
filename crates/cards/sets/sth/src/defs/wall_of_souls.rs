use crate::helpers::*;
use crate::ids::WALL_OF_SOULS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Wall of Souls: Defender (This creature can't attack.)
// Whenever this creature is dealt combat damage, it deals that much damage to target opponent or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WALL_OF_SOULS, "Wall of Souls", "{1}{B}", &["Wall"], 0, 4)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::RecipientDealtDamage)
                        .object(ObjectFilter::attached_self())
                        .with(EventPredicate::Combat(true)),
                ),
                vec![opponent_or_planeswalker()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::EventAmount,
                },
            )
            .with_text("Whenever this creature is dealt combat damage, it deals that much damage to target opponent or planeswalker."),
        )
}
