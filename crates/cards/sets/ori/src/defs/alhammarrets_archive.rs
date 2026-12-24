use crate::ids::ALHAMMARRETS_ARCHIVE;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::turn::Step;

// Alhammarret's Archive: If you would gain life, you gain twice that much life instead.
// If you would draw a card except the first one you draw in each of your draw steps, draw two cards instead.
pub fn card() -> CardDefinition {
    // The first draw of your draw step: it's your turn, in its draw step,
    // and you haven't drawn yet this step.
    let first_draw_of_your_draw_step = Condition::All(vec![
        Condition::YourTurn,
        Condition::DuringStep(Step::Draw),
        Condition::Not(Box::new(Condition::AmountAtLeast {
            amount: Amount::CountEvents {
                event: EventFilter::drew(Who::You),
                window: Window::ThisStep,
            },
            n: 1,
        })),
    ]);
    CardDefinition::artifact(ALHAMMARRETS_ARCHIVE, "Alhammarret's Archive", "{5}")
        .legendary()
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::life_gained(Who::You),
            instead: Instead::Double,
        }))
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::Draw {
                who: Who::You,
                condition: Some(Condition::Not(Box::new(first_draw_of_your_draw_step))),
                already_drawn: 0,
            },
            instead: Instead::Double,
        }))
}
