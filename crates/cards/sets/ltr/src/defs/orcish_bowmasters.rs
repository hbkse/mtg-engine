use crate::ids::ORCISH_BOWMASTERS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Orcish Bowmasters: Flash
// When this creature enters and whenever an opponent draws a card except the first one they draw in each of their draw steps, this creature deals 1 damage to any target. Then amass Orcs 1.
pub fn card() -> CardDefinition {
    // "Except the first one they draw in each of their draw steps": it's
    // their draw step and this is the first card they've drawn in it.
    let first_in_their_draw_step = Condition::All(vec![
        Condition::Not(Box::new(Condition::YourTurn)),
        Condition::DuringStep(Step::Draw),
        Condition::Not(Box::new(Condition::AmountAtLeast {
            amount: Amount::CountEvents {
                event: EventFilter::drew(Who::Opponent),
                window: Window::ThisStep,
            },
            n: 2,
        })),
    ]);
    CardDefinition::creature(
        ORCISH_BOWMASTERS,
        "Orcish Bowmasters",
        "{1}{B}",
        &["Orc", "Archer"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                Trigger::While {
                    trigger: Box::new(Trigger::draws(Who::Opponent, None)),
                    condition: Condition::Not(Box::new(first_in_their_draw_step)),
                },
            ]),
            vec![TargetSpec::any_target()],
            Effect::seq(vec![Effect::damage(1, 0), Effect::amass_you("Orc", 1)]),
        )
        .with_text("When this creature enters and whenever an opponent draws a card except the first one they draw in each of their draw steps, this creature deals 1 damage to any target. Then amass Orcs 1."),
    )
}
