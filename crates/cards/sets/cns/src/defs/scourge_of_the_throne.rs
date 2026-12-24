use crate::ids::SCOURGE_OF_THE_THRONE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Scourge of the Throne: Flying
// Dethrone (Whenever this creature attacks the player with the most life or tied for most life, put a +1/+1 counter on it.)
// Whenever this creature attacks for the first time each turn, if it's attacking the player with the most life or tied for most life, untap all attacking creatures. After this phase, there is an additional combat phase.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCOURGE_OF_THE_THRONE,
        "Scourge of the Throne",
        "{4}{R}{R}",
        &["Dragon"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::dethrone())
    .with_ability(
        Ability::triggered_if(
            // Rule 603.2: the first time it attacks this turn, whatever it attacked.
            Trigger::On(
                EventFilter::new(EventKind::Attacked)
                    .object(ObjectFilter::attached_self())
                    .with(EventPredicate::NthAboutObject(1)),
            ),
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::creature().attacking_player(ControllerFilter::MostLife),
            },
            vec![],
            Effect::seq(vec![
                Effect::Untap(Objects::Matching(ObjectFilter::creature().attacking())),
                Effect::additional_combat_phase(),
            ]),
        )
        .with_text("Whenever this creature attacks for the first time each turn, if it's attacking the player with the most life or tied for most life, untap all attacking creatures. After this phase, there is an additional combat phase."),
    )
}
