use crate::helpers::*;
use crate::ids::BLOOD_MONEY;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::ObjectFilter;

// Blood Money: Destroy all creatures. For each nontoken creature destroyed this way, you create a tapped Treasure token.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BLOOD_MONEY, "Blood Money", "{5}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
            // Rule 701.8a: destroyed, wherever it went (614.6), judged as it
            // last existed (608.2h).
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("clb", token_ids::TREASURE),
                Amount::CountEvents {
                    event: EventFilter::new(EventKind::Destroyed)
                        .object(ObjectFilter::creature().token(false)),
                    window: Window::ThisResolution,
                },
            )
            .tokens_tapped(),
        ]),
    )
}
