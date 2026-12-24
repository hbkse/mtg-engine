use crate::helpers::*;
use crate::ids::CLOUDPIERCER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;

// Cloudpiercer: Mutate {3}{R} (If you cast this spell for its mutate cost, put it over or under target non-Human creature you own. They mutate into the creature on top plus all abilities from under it.)
// Reach
// Whenever this creature mutates, you may discard a card. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CLOUDPIERCER, "Cloudpiercer", "{4}{R}", &["Dinosaur"], 5, 4)
        .mutate("{3}{R}")
        .with_keywords(&[Keyword::Reach])
        .with_ability(
            Ability::triggered(
                Trigger::this_mutates(),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        discard(1),
                        Effect::when(
                            Condition::Happened {
                                event: EventFilter::discarded(Who::You),
                                window: Window::ThisResolution,
                            },
                            Effect::draw(1),
                        ),
                    ])),
                },
            )
            .with_text(
                "Whenever this creature mutates, you may discard a card. If you do, draw a card.",
            ),
        )
}
