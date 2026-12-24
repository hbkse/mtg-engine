use crate::ids::DONT_BLINK;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate};

// Don't Blink: Until end of turn, if one or more creatures would enter from exile or after being cast from exile, their owners shuffle them into their libraries instead.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    let any = |p| ObjectFilter::in_zone(FilterZone::Any).with(p);
    CardDefinition::instant(DONT_BLINK, "Don't Blink", "{1}{U}")
        .spell(
            vec![],
            // Rule 614.12.
            Effect::player_gets(
                PlayerRef::Controller,
                StaticAbility::Replace {
                    event: ProposedEvent::Enters {
                        what: ObjectFilter::creature().any_of(vec![
                            any(Predicate::EnteredFrom(FilterZone::Exile)),
                            any(Predicate::CastFrom(FilterZone::Exile)),
                        ]),
                    },
                    instead: Instead::ShuffleIntoLibrary,
                },
            ),
        )
        .with_ability(Ability::cycling("{2}"))
}
