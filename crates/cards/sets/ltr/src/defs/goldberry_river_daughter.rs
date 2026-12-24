use crate::helpers::*;
use crate::ids::GOLDBERRY_RIVER_DAUGHTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Goldberry, River-Daughter: {T}: Move a counter of each kind not on Goldberry from another target permanent you control onto Goldberry.
// {U}, {T}: Move one or more counters from Goldberry onto another target permanent you control. If you do, draw a card.
pub fn card() -> CardDefinition {
    let another = || TargetSpec::object(ObjectFilter::permanent().you_control().other());
    CardDefinition::creature(
        GOLDBERRY_RIVER_DAUGHTER,
        "Goldberry, River-Daughter",
        "{1}{U}",
        &["Nymph"],
        1,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![another()],
            Effect::MoveCounterOfEachNewKind {
                from: Objects::Target(0),
                to: Objects::This,
            },
        )
        .with_text("{T}: Move a counter of each kind not on Goldberry from another target permanent you control onto Goldberry."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::Tap],
            vec![another()],
            Effect::seq(vec![
                Effect::MoveChosenCounters {
                    from: Objects::This,
                    to: Objects::Target(0),
                }
                .named("moved"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("moved"),
                        n: 1,
                    },
                    Effect::draw(1),
                ),
            ]),
        )
        .with_text("{U}, {T}: Move one or more counters from Goldberry onto another target permanent you control. If you do, draw a card."),
    )
}
