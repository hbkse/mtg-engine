use crate::ids::THE_ENDSTONE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// The Endstone: Whenever you play a land or cast a spell, draw a card.
// At the beginning of your end step, your life total becomes half your starting life total, rounded up.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_ENDSTONE, "The Endstone", "{7}")
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::On(EventFilter::new(EventKind::LandPlayed).by(Who::You)),
                    Trigger::casts(Who::You, ObjectFilter::spell()),
                ]),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever you play a land or cast a spell, draw a card."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                // Rule 119.5: the player gains or loses the difference.
                Effect::SetLifeTotal {
                    player: PlayerRef::Controller,
                    amount: Amount::Half {
                        of: Box::new(Amount::StartingLife),
                        round_up: true,
                    },
                },
            )
            .with_text("At the beginning of your end step, your life total becomes half your starting life total, rounded up."),
        )
}
