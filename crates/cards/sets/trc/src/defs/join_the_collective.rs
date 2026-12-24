use crate::helpers::*;
use crate::ids::JOIN_THE_COLLECTIVE;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Join the Collective: Destroy all creatures. Create X 1/1 colorless Borg artifact creature tokens, where X is the number of nonartifact creatures destroyed this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(JOIN_THE_COLLECTIVE, "Join the Collective", "{5}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
            // Rule 701.8a: those destroyed, as they last existed on the
            // battlefield, wherever they went.
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("trc", token_ids::BORG),
                Amount::CountEvents {
                    event: EventFilter::new(EventKind::Destroyed).object(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .with_type(CardType::Creature)
                            .not_type(CardType::Artifact),
                    ),
                    window: Window::ThisResolution,
                },
            ),
        ]),
    )
}
