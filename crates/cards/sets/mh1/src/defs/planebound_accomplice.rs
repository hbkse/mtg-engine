use crate::helpers::*;
use crate::ids::PLANEBOUND_ACCOMPLICE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Planebound Accomplice: {R}: You may put a planeswalker card from your hand onto the battlefield. Sacrifice it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PLANEBOUND_ACCOMPLICE,
        "Planebound Accomplice",
        "{2}{R}",
        &["Human", "Wizard"],
        1,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_hand().with_type(CardType::Planeswalker),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                }
                .named("taken"),
                // Rule 603.7c: only if a card was put onto the battlefield.
                Effect::when(
                    Condition::Happened {
                        event: EventFilter::new(EventKind::ZoneChange)
                            .from(FilterZone::Hand)
                            .to(FilterZone::Battlefield),
                        window: Window::ThisResolution,
                    },
                    at_next_end_step(Effect::sacrifice(Objects::named("taken"))),
                ),
            ]),
        )
        .with_text("{R}: You may put a planeswalker card from your hand onto the battlefield. Sacrifice it at the beginning of the next end step."),
    )
}
