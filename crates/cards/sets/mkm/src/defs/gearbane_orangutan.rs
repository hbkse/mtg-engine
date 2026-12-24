use crate::helpers::*;
use crate::ids::GEARBANE_ORANGUTAN;
use mtg_engine_core::ability::{Ability, Keyword::Reach, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Gearbane Orangutan: Reach
// When this creature enters, choose one —
// • Destroy up to one target artifact.
// • Sacrifice an artifact. If you do, put two +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    let artifact = || ObjectFilter::permanent().with_type(Artifact);
    CardDefinition::creature(
        GEARBANE_ORANGUTAN,
        "Gearbane Orangutan",
        "{2}{R}",
        &["Ape"],
        2,
        2,
    )
    .with_keywords(&[Reach])
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![TargetSpec::object(artifact()).optional()],
                    Effect::Destroy(Objects::Target(0)),
                ),
                (
                    vec![],
                    Effect::seq(vec![
                        Effect::PlayerSacrifices {
                            player: PlayerRef::Controller,
                            filter: artifact().you_control(),
                            count: mtg_engine_core::effect::Amount::Fixed(1),
                        },
                        Effect::when(
                            Condition::Happened {
                                event: EventFilter::new(EventKind::Sacrificed)
                                    .object(ObjectFilter::in_zone(FilterZone::Any).with_type(Artifact)),
                                window: Window::ThisResolution,
                            },
                            plus_one(Objects::This, 2),
                        ),
                    ]),
                ),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Destroy up to one target artifact.\n• Sacrifice an artifact. If you do, put two +1/+1 counters on this creature."),
    )
}
