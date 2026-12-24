use crate::helpers::*;
use crate::ids::PARADOXICAL_OUTCOME;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Paradoxical Outcome: Return any number of target nonland, nontoken permanents you control to their owners' hands. Draw a card for each card returned to your hand this way.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PARADOXICAL_OUTCOME, "Paradoxical Outcome", "{3}{U}").spell(
        vec![TargetSpec::object(nonland_permanent().you_control().token(false)).any_number()],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::EachTarget),
            // "Returned to your hand": the cards that went to your hand
            // (a permanent you control but don't own goes to its owner's).
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::CountEvents {
                    event: EventFilter::new(EventKind::ZoneChange)
                        .from(FilterZone::Battlefield)
                        .to(FilterZone::Hand)
                        .object(ObjectFilter::in_zone(FilterZone::Any).you_own()),
                    window: Window::ThisResolution,
                },
            },
        ]),
    )
}
