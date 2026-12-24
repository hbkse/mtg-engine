use crate::ids::KAYAS_WRATH;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Kaya's Wrath: Destroy all creatures. You gain life equal to the number of creatures you controlled that were destroyed this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(KAYAS_WRATH, "Kaya's Wrath", "{W}{W}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
            // Rule 701.8a: destroyed, as each was controlled when it was.
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::CountEvents {
                    event: EventFilter::new(EventKind::Destroyed)
                        .object(
                            ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature),
                        )
                        .with(EventPredicate::PlayerIs(PlayerRef::Controller)),
                    window: Window::ThisResolution,
                },
            },
        ]),
    )
}
