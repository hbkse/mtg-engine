use crate::helpers::*;
use crate::ids::INDOCTRINATION_ATTENDANT;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Indoctrination Attendant: Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
// When this creature enters, you may return another permanent you control to its owner's hand. If you do, create a 1/1 colorless Phyrexian Mite artifact creature token with toxic 1 and "This token can't block." (Players dealt combat damage by it also get a poison counter.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INDOCTRINATION_ATTENDANT,
        "Indoctrination Attendant",
        "{3}{W}",
        &["Phyrexian", "Cleric"],
        3,
        4,
    )
    .with_ability(Ability::toxic(1))
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        ObjectFilter::permanent().you_control().other(),
                        1,
                    ).named("chosen"),
                    Effect::ReturnToHand(Objects::named("chosen")),
                ])),
            },
            // "If you do": a permanent was returned by this resolution.
            Effect::when(
                Condition::Happened {
                    event: EventFilter::new(EventKind::ZoneChange)
                        .from(FilterZone::Battlefield)
                        .to(FilterZone::Hand),
                    window: Window::ThisResolution,
                },
                Effect::create_tokens(token("one", token_ids::PHYREXIAN_MITE), 1),
            ),
        ]))
        .with_text("When this creature enters, you may return another permanent you control to its owner's hand. If you do, create a 1/1 colorless Phyrexian Mite artifact creature token with toxic 1 and \"This token can't block.\""),
    )
}
