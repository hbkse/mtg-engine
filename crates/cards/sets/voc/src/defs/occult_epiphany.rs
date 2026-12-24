use crate::helpers::*;
use crate::ids::OCCULT_EPIPHANY;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Occult Epiphany: Draw X cards, then discard X cards. Create a 1/1 white Spirit creature token with flying for each card type among cards discarded this way.
pub fn card() -> CardDefinition {
    CardDefinition::instant(OCCULT_EPIPHANY, "Occult Epiphany", "{X}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::X,
            },
            Effect::Discard {
                player: PlayerRef::Controller,
                count: Some(Amount::X),
            },
            // Rule 608.2h: the card types among the cards discarded this way.
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("voc", token_ids::SPIRIT_1_1_WHITE_FLYING),
                Amount::CardTypesAmongEvents {
                    event: EventFilter::new(EventKind::Discarded)
                        .object(ObjectFilter::in_zone(FilterZone::Any)),
                    window: Window::ThisResolution,
                },
            ),
        ]),
    )
}
