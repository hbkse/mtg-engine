use crate::ids::DEADLY_TEMPEST;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Deadly Tempest: Destroy all creatures. Each player loses life equal to the number of creatures they controlled that were destroyed this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEADLY_TEMPEST, "Deadly Tempest", "{4}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
            // Rule 701.8a: destroyed, as each was controlled when it was.
            Effect::LoseLife {
                player: PlayerRef::EachPlayer,
                amount: Amount::CountEvents {
                    event: EventFilter::new(EventKind::Destroyed)
                        .object(
                            ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature),
                        )
                        .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                    window: Window::ThisResolution,
                },
            },
        ]),
    )
}
