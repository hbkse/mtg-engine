use crate::ids::FALLERS_FAITHFUL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{EventRole, FilterZone, ObjectFilter, TargetSpec};

// Faller's Faithful: When this creature enters, destroy up to one other target creature. If that creature wasn't dealt damage this turn, its controller draws two cards.
pub fn card() -> CardDefinition {
    let destroy = || Effect::Destroy(Objects::Target(0));
    CardDefinition::creature(
        FALLERS_FAITHFUL,
        "Faller's Faithful",
        "{2}{B}",
        &["Human", "Wizard"],
        3,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().other()).optional()],
            // Whether it was dealt damage is judged before it's destroyed;
            // "its controller" is then its last known controller.
            Effect::if_else(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::in_zone(FilterZone::Battlefield).except(
                        ObjectFilter::in_zone(FilterZone::Any).events_this_turn(
                            EventFilter::new(EventKind::DamageDealt),
                            EventRole::Object,
                        ),
                    ),
                },
                Effect::seq(vec![
                    destroy(),
                    Effect::DrawCards {
                        player: PlayerRef::ControllerOfTarget(0),
                        count: Amount::Fixed(2),
                    },
                ]),
                destroy(),
            ),
        )
        .with_text("When this creature enters, destroy up to one other target creature. If that creature wasn't dealt damage this turn, its controller draws two cards."),
    )
}
