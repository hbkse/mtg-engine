use crate::ids::BRIARBRIDGE_PATROL;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType::Creature;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};
use mtg_engine_core::turn::Step;

// Briarbridge Patrol: Whenever this creature deals damage to one or more creatures, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// At the beginning of each end step, if you sacrificed three or more Clues this turn, you may put a creature card from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRIARBRIDGE_PATROL,
        "Briarbridge Patrol",
        "{3}{G}",
        &["Human", "Warrior"],
        3,
        3,
    )
    // Rule 603.2c: once for the creatures it damages at the same time.
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::DamageDealt)
                    .source(ObjectFilter::attached_self())
                    .object(ObjectFilter::creature()),
            ),
            vec![],
            Effect::investigate(),
        )
        .with_text("Whenever this creature deals damage to one or more creatures, investigate."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            Condition::AmountAtLeast {
                amount: Amount::CountEvents {
                    event: EventFilter::new(EventKind::Sacrificed)
                        .by(Who::You)
                        .object(ObjectFilter::in_zone(FilterZone::Any).subtype("Clue")),
                    window: Window::ThisTurn,
                },
                n: 3,
            },
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand().with_type(Creature),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("At the beginning of each end step, if you sacrificed three or more Clues this turn, you may put a creature card from your hand onto the battlefield."),
    )
}
