use crate::helpers::*;
use crate::ids::PAIN_MAGNIFICATION;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};

// Pain Magnification: Whenever an opponent is dealt 3 or more damage by a single source, that player discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PAIN_MAGNIFICATION, "Pain Magnification", "{1}{B}{R}")
        .with_ability(
            Ability::triggered(
                // Rule 120.3: one `DamageDealt` event per source and recipient.
                Trigger::On(
                    EventFilter::new(EventKind::DamageDealt)
                        .by(Who::Opponent)
                        .with(EventPredicate::AmountAtLeast(3)),
                ),
                vec![],
                discard_for(1, PlayerRef::Triggering),
            )
            .with_text("Whenever an opponent is dealt 3 or more damage by a single source, that player discards a card."),
        )
}
