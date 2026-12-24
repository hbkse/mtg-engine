use crate::helpers::*;
use crate::ids::EVOLVED_SPINODERM;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Evolved Spinoderm: This creature enters with four oil counters on it.
// This creature has trample as long as it has two or fewer oil counters on it. Otherwise, it has hexproof.
// At the beginning of your upkeep, remove an oil counter from this creature. Then if it has no oil counters on it, sacrifice it.
pub fn card() -> CardDefinition {
    let three_or_more = || Condition::AmountAtLeast {
        amount: oil_on_this(),
        n: 3,
    };
    let grant = |keyword: Keyword| StaticAbility::GrantAbility {
        filter: ObjectFilter::attached_self(),
        ability: Box::new(Ability::Keyword(keyword)),
    };
    CardDefinition::creature(
        EVOLVED_SPINODERM,
        "Evolved Spinoderm",
        "{2}{G}{G}",
        &["Phyrexian", "Beast"],
        5,
        5,
    )
    .with_ability(enters_with_oil(4))
    .with_ability(self_static(
        Condition::Not(Box::new(three_or_more())),
        grant(Keyword::Trample),
    ))
    .with_ability(self_static(three_or_more(), grant(Keyword::Hexproof)))
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::RemoveCounters {
                    from: Objects::This,
                    counter: oil(),
                    count: Amount::Fixed(1),
                },
                Effect::when(
                    Condition::AmountEquals {
                        amount: oil_on_this(),
                        n: 0,
                    },
                    Effect::sacrifice(Objects::This),
                ),
            ]),
        )
        .with_text("At the beginning of your upkeep, remove an oil counter from this creature. Then if it has no oil counters on it, sacrifice it."),
    )
}
