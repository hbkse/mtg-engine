use crate::helpers::*;
use crate::ids::SINISTER_CONCIERGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Sinister Concierge: When this creature dies, you may exile it and put three time counters on it. If you do, exile up to one target creature and put three time counters on it. Each card exiled this way that doesn't have suspend gains suspend. (For each card with suspend, its owner removes a time counter from it at the beginning of their upkeep. When the last is removed, they may cast it without paying its mana cost. Those creature spells have haste.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SINISTER_CONCIERGE,
        "Sinister Concierge",
        "{1}{U}",
        &["Human", "Wizard"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::creature().optional()],
            Effect::seq(vec![
                Effect::Optional {
                    effect: Box::new(Effect::exile(Objects::This)),
                }
                .named("itself"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("itself"),
                        n: 1,
                    },
                    Effect::seq(vec![
                        put_counters(Objects::named("itself"), CounterKind::time(), 3),
                        Effect::exile(Objects::Target(0)).named("target"),
                        put_counters(Objects::named("target"), CounterKind::time(), 3),
                        Effect::gain_suspend(Objects::named("itself")),
                        Effect::gain_suspend(Objects::named("target")),
                    ]),
                ),
            ]),
        )
        .with_text("When this creature dies, you may exile it and put three time counters on it. If you do, exile up to one target creature and put three time counters on it. Each card exiled this way that doesn't have suspend gains suspend."),
    )
}
