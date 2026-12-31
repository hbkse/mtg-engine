use crate::ids::AVENGERS_ASSEMBLE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Avengers Assemble!: Flash
// Heroes you control get +2/+2.
// At the beginning of each end step, if you attacked with a Hero this turn or a Hero entered the battlefield under your control this turn, draw a card.
pub fn card() -> CardDefinition {
    let hero = || ObjectFilter::permanent().subtype("Hero");
    CardDefinition::enchantment(AVENGERS_ASSEMBLE, "Avengers Assemble!", "{4}{W}")
        .with_keywords(&[Keyword::Flash])
        .with_ability(Ability::anthem(hero().you_control(), 2, 2))
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::End, Who::Any),
                Condition::Any(vec![
                    Condition::happened_this_turn(
                        EventFilter::new(EventKind::Attacked)
                            .by(Who::You)
                            .object(hero()),
                    ),
                    // Rule 110.2: under your control as it entered.
                    Condition::happened_this_turn(EventFilter::enters(hero()).by(Who::You)),
                ]),
                vec![],
                Effect::draw(1),
            )
            .with_text("At the beginning of each end step, if you attacked with a Hero this turn or a Hero entered the battlefield under your control this turn, draw a card."),
        )
}
