use crate::helpers::{creatures_you_control, plus_one_counter};
use crate::ids::BREATHLESS_KNIGHT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Breathless Knight: Flying, lifelink
// Whenever this creature or another creature you control enters, if that creature entered from a graveyard or you cast it from a graveyard, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    // "This creature or another creature you control".
    let entering = || {
        ObjectFilter::permanent()
            .any_of(vec![ObjectFilter::attached_self(), creatures_you_control()])
    };
    // Rule 603.6a: it entered from a graveyard, anyone's, or it was a spell
    // you cast from one (601.2a, 400.7d: who cast it, whoever controls it now).
    let from_a_graveyard =
        EventFilter::enters(entering()).with(EventPredicate::From(FilterZone::Graveyard));
    let cast_from_a_graveyard = EventFilter::enters(
        entering()
            .cast_from(FilterZone::Graveyard)
            .cast_by(ControllerFilter::You),
    );
    CardDefinition::creature(BREATHLESS_KNIGHT, "Breathless Knight", "{1}{W}{B}", &["Spirit", "Knight"], 2, 2)
        .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::On(from_a_graveyard),
                    Trigger::On(cast_from_a_graveyard),
                ]),
                vec![],
                plus_one_counter(Objects::This),
            )
            .with_text("Whenever this creature or another creature you control enters, if that creature entered from a graveyard or you cast it from a graveyard, put a +1/+1 counter on this creature."),
        )
}
