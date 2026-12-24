use crate::ids::TAX_COLLECTOR;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tax Collector: When this creature enters, choose one —
// • Tax — Until your next turn, spells your opponents cast cost {1} more to cast.
// • Arrest — Detain target creature an opponent controls. (Until your next turn, that creature can't attack or block and its activated abilities can't be activated.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TAX_COLLECTOR,
        "Tax Collector",
        "{1}{W}",
        &["Human", "Advisor"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![],
                    Effect::UntilYourNextTurn(Box::new(Effect::grant_player_abilities(vec![
                        Ability::Static(StaticAbility::CostIncrease {
                            spells: ObjectFilter::spell().opponent_controls(),
                            amount: 1,
                        }),
                    ]))),
                ),
                (
                    vec![TargetSpec::creature().opponent_controls()],
                    Effect::detain(Objects::Target(0)),
                ),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Tax — Until your next turn, spells your opponents cast cost {1} more to cast.\n• Arrest — Detain target creature an opponent controls. (Until your next turn, that creature can't attack or block and its activated abilities can't be activated.)"),
    )
}
