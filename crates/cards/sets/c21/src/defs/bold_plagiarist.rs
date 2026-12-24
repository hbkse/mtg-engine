use crate::ids::BOLD_PLAGIARIST;
use mtg_engine_core::ability::{Ability, Keyword::Flash, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, That};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Bold Plagiarist: Flash
// Whenever an opponent puts one or more counters on a creature they control, they put the same number and kind of counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOLD_PLAGIARIST,
        "Bold Plagiarist",
        "{3}{B}",
        &["Vampire", "Rogue"],
        2,
        2,
    )
    .with_keywords(&[Flash])
    .with_ability(
        Ability::triggered(
            // Rule 603.2c: once for each creature, all the kinds of
            // counters put on it at once together.
            Trigger::OneOrMoreOnEach(
                EventFilter::new(EventKind::CountersPut)
                    .object(ObjectFilter::creature().opponent_controls())
                    .by(Who::Opponent),
            ),
            vec![],
            // Rule 122.6: the opponent puts them.
            Effect::PerformedBy {
                player: PlayerRef::ControllerOf(That::Triggering),
                effect: Box::new(Effect::PutThoseCounters { on: Objects::This }),
            },
        )
        .with_text("Whenever an opponent puts one or more counters on a creature they control, they put the same number and kind of counters on this creature."),
    )
}
