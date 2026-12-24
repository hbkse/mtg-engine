use crate::helpers::*;
use crate::ids::CEASELESS_CONFLICT;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Ceaseless Conflict: Destroy all creatures. Then create a 3/2 red and white Spirit creature token for each nontoken creature you controlled that was destroyed this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CEASELESS_CONFLICT, "Ceaseless Conflict", "{3}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("soc", token_ids::SPIRIT_3_2_WHITE_RED),
                // Rule 701.8a: destroyed, as each was controlled when it was.
                Amount::CountEvents {
                    event: EventFilter::new(EventKind::Destroyed)
                        .object(
                            ObjectFilter::in_zone(FilterZone::Any)
                                .with_type(CardType::Creature)
                                .token(false),
                        )
                        .with(EventPredicate::PlayerIs(PlayerRef::Controller)),
                    window: Window::ThisResolution,
                },
            ),
        ]),
    )
}
