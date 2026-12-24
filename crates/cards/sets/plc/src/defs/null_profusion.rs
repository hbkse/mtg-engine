use crate::ids::NULL_PROFUSION;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Null Profusion: Skip your draw step.
// Whenever you play a card, draw a card.
// Your maximum hand size is two.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(NULL_PROFUSION, "Null Profusion", "{4}{B}{B}")
        .with_ability(Ability::Static(StaticAbility::SkipStep {
            who: Who::You,
            step: Step::Draw,
        }))
        .with_ability(
            // Rules 305.1 / 601 / 108.2: playing a card is casting a spell that
            // is one (not a copy of a card) or playing a land.
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::casts(Who::You, ObjectFilter::spell().represented_by_card()),
                    Trigger::On(EventFilter::new(EventKind::LandPlayed).by(Who::You)),
                ]),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever you play a card, draw a card."),
        )
        .with_ability(Ability::Static(StaticAbility::MaximumHandSize(
            Amount::Fixed(2),
        )))
}
