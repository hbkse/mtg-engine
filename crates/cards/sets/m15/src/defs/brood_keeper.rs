use crate::helpers::*;
use crate::ids::BROOD_KEEPER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Brood Keeper: Whenever an Aura becomes attached to this creature, create a 2/2 red Dragon creature token with flying. It has "{R}: This creature gets +1/+0 until end of turn."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BROOD_KEEPER,
        "Brood Keeper",
        "{3}{R}",
        &["Human", "Shaman"],
        2,
        3,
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
            Effect::create_tokens(token("m15", token_ids::DRAGON_2_2_RED), 1),
        )
        .with_text("Whenever an Aura becomes attached to this creature, create a 2/2 red Dragon creature token with flying. It has \"{R}: This creature gets +1/+0 until end of turn.\""),
    )
}
