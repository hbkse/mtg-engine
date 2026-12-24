use crate::helpers::*;
use crate::ids::DEMONIC_JUNKER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Demonic Junker: Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
// When this Vehicle enters, for each player, destroy up to one target creature that player controls. If a creature you controlled was destroyed this way, put two +1/+1 counters on this Vehicle.
// Crew 2
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DEMONIC_JUNKER, "Demonic Junker", "{6}{B}")
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 3)
        .with_ability(Ability::Affinity(
            ObjectFilter::permanent().with_type(CardType::Artifact),
        ))
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().any_number().one_per_controller()],
                Effect::seq(vec![
                    Effect::Destroy(Objects::EachTarget),
                    Effect::when(
                        Condition::Happened {
                            // Rule 701.8a: destroyed, wherever it went
                            // (614.6), judged as it last existed (608.2h).
                            event: EventFilter::new(EventKind::Destroyed)
                                .object(ObjectFilter::creature().you_control()),
                            window: Window::ThisResolution,
                        },
                        plus_one(Objects::This, 2),
                    ),
                ]),
            )
            .with_text("When this Vehicle enters, for each player, destroy up to one target creature that player controls. If a creature you controlled was destroyed this way, put two +1/+1 counters on this Vehicle."),
        )
        .with_ability(Ability::crew(2))
}
