use crate::helpers::*;
use crate::ids::PHYREXIAN_REBIRTH;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::*;

// Phyrexian Rebirth: Destroy all creatures, then create an X/X colorless Phyrexian Horror artifact creature token, where X is the number of creatures destroyed this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PHYREXIAN_REBIRTH, "Phyrexian Rebirth", "{4}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
            // Rule 701.8a: those destroyed (regenerated or indestructible ones
            // weren't), wherever they went.
            Effect::sized_tokens(
                token("mbs", token_ids::PHYREXIAN_HORROR_X_X_COLORLESS),
                Amount::Fixed(1),
                Amount::CountEvents {
                    event: EventFilter::new(EventKind::Destroyed).object(
                        ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature),
                    ),
                    window: Window::ThisResolution,
                },
            ),
        ]),
    )
}
