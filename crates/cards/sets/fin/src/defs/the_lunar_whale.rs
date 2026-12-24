use crate::ids::THE_LUNAR_WHALE;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::ObjectFilter;

// The Lunar Whale: Flying
// You may look at the top card of your library any time.
// As long as The Lunar Whale attacked this turn, you may play the top card of your library.
// Crew 1
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_LUNAR_WHALE, "The Lunar Whale", "{3}{U}")
        .legendary()
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 5)
        .with_keywords(&[Flying])
        .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
        // Rule 601.3 / 305.1: playing the top card of the library.
        .with_ability(Ability::as_long_as(
            Condition::Happened {
                event: EventFilter::new(EventKind::Attacked)
                    .with(EventPredicate::Object(ObjectFilter::attached_self())),
                window: Window::ThisTurn,
            },
            StaticAbility::MayPlay {
                exiled_instead_of_graveyard: false,
                filter: ObjectFilter::card_in_library()
                    .you_control()
                    .top_of_library(),
                cast_only: false,
                free: false,
                once_per_type: false,
                condition: None,
                additional_costs: vec![],
                life_for_mana_value: false,
            },
        ))
        .with_ability(Ability::crew(1))
}
