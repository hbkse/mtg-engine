use crate::ids::RECIPROCATE;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::event::Window;
use mtg_engine_core::target::EventRole;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::Predicate;
use mtg_engine_core::target::TargetSpec;

// Reciprocate: Exile target creature that dealt damage to you this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RECIPROCATE, "Reciprocate", "{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().with(
            Predicate::EventsThisTurn {
                event: Box::new(EventFilter::player_dealt_damage(Who::You, None)),
                role: EventRole::Source,
                min: 1,
                max: None,
                window: Window::ThisTurn,
            },
        ))],
        Effect::exile(Objects::Target(0)),
    )
}
