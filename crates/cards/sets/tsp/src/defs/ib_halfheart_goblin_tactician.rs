use crate::helpers::*;
use crate::ids::IB_HALFHEART_GOBLIN_TACTICIAN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Ib Halfheart, Goblin Tactician: Whenever another Goblin you control becomes blocked, sacrifice it. If you do, it deals 4 damage to each creature blocking it.
// Sacrifice two Mountains: Create two 1/1 red Goblin creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IB_HALFHEART_GOBLIN_TACTICIAN,
        "Ib Halfheart, Goblin Tactician",
        "{3}{R}",
        &["Goblin", "Advisor"],
        3,
        2,
    )
    .legendary()
    .with_ability(
        // Rule 509.3c.
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::permanent()
                    .subtype("Goblin")
                    .you_control()
                    .other(),
                each_creature: false,
                by: None,
            },
            vec![],
            Effect::seq(vec![
                Effect::sacrifice(Objects::Triggering),
                Effect::when(
                    Condition::Happened {
                        event: EventFilter::new(EventKind::Sacrificed),
                        window: Window::ThisResolution,
                    },
                    Effect::DealDamage {
                        from: Objects::Triggering,
                        to: DamageTo::Each(ObjectFilter::creature().blocking(
                            ObjectFilter::permanent().with(Predicate::Is(Objects::Triggering)),
                        )),
                        amount: Amount::Fixed(4),
                    },
                ),
            ]),
        )
        .with_text("Whenever another Goblin you control becomes blocked, sacrifice it. If you do, it deals 4 damage to each creature blocking it."),
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Mountain").you_control()),
                Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Mountain").you_control()),
            ],
            vec![],
            Effect::create_tokens(token("tsp", token_ids::GOBLIN_1_1_RED), 2),
        )
        .with_text("Sacrifice two Mountains: Create two 1/1 red Goblin creature tokens."),
    )
}
