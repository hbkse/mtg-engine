use crate::ids::NECRODOMINANCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventPredicate, Window};
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Necrodominance: Skip your draw step.
// At the beginning of your end step, you may pay any amount of life. If you do, draw that many cards.
// Your maximum hand size is five.
// If a card or token would be put into your graveyard from anywhere, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(NECRODOMINANCE, "Necrodominance", "{B}{B}{B}")
        .legendary()
        .with_ability(Ability::Static(StaticAbility::SkipStep {
            who: Who::You,
            step: Step::Draw,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::AnyAmountOfLife,
                    then: Some(Box::new(Effect::DrawCards {
                        player: PlayerRef::Controller,
                        // "That many": the life paid this way.
                        count: Amount::SumEvents {
                            event: EventFilter::life_lost(Who::You).with(EventPredicate::LifePaid),
                            window: Window::ThisResolution,
                        },
                    })),
                    otherwise: None,
                },
            )
            .with_text("At the beginning of your end step, you may pay any amount of life. If you do, draw that many cards."),
        )
        .with_ability(Ability::Static(StaticAbility::MaximumHandSize(
            Amount::Fixed(5),
        )))
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard {
                what: ObjectFilter::in_zone(FilterZone::Any).you_own(),
            },
            instead: Instead::Exile,
        }))
}
