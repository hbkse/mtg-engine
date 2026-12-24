use crate::helpers::*;
use crate::ids::DARKSTEEL_REACTOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Darksteel Reactor: Indestructible (Effects that say "destroy" don't destroy this artifact.)
// At the beginning of your upkeep, you may put a charge counter on this artifact.
// When this artifact has twenty or more charge counters on it, you win the game.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DARKSTEEL_REACTOR, "Darksteel Reactor", "{4}")
        .with_keywords(&[Keyword::Indestructible])
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::Optional {
                    effect: Box::new(put_counters(Objects::This, named("charge"), 1)),
                },
            )
            .with_text(
                "At the beginning of your upkeep, you may put a charge counter on this artifact.",
            ),
        )
        .with_ability(
            Ability::triggered(
                Trigger::State(Condition::AmountAtLeast {
                    amount: charge_counters(),
                    n: 20,
                }),
                vec![],
                Effect::win_the_game(),
            )
            .with_text(
                "When this artifact has twenty or more charge counters on it, you win the game.",
            ),
        )
}
