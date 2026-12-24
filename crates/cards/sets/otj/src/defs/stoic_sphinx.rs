use crate::ids::STOIC_SPHINX;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::event::Window;
use mtg_engine_core::target::ObjectFilter;

// Stoic Sphinx: Flash
// Flying
// This creature has hexproof as long as you haven't cast a spell this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STOIC_SPHINX, "Stoic Sphinx", "{2}{U}{U}", &["Sphinx"], 5, 3)
        .with_keywords(&[Flash, Flying])
        .with_ability(Ability::as_long_as(
            // Any spell, from anywhere.
            Condition::Not(Box::new(Condition::Happened {
                event: EventFilter::cast(Who::You, ObjectFilter::spell()),
                window: Window::ThisTurn,
            })),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Hexproof)),
            },
        ))
}
