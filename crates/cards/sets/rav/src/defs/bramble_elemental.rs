use crate::helpers::*;
use crate::ids::BRAMBLE_ELEMENTAL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Bramble Elemental: Whenever an Aura becomes attached to this creature, create two 1/1 green Saproling creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRAMBLE_ELEMENTAL,
        "Bramble Elemental",
        "{3}{G}{G}",
        &["Elemental"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::BecameAttached)
                    .object(ObjectFilter::attached_self())
                    .with(EventPredicate::Source(
                        ObjectFilter::in_zone(FilterZone::Any).subtype("Aura"),
                    )),
            ),
            vec![],
            Effect::create_tokens(token("rav", token_ids::SAPROLING), 2),
        )
        .with_text("Whenever an Aura becomes attached to this creature, create two 1/1 green Saproling creature tokens."),
    )
}
