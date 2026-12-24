use crate::helpers::*;
use crate::ids::BECKETT_MARINER_IMPETUOUS_ENSIGN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Beckett Mariner, Impetuous Ensign: First strike
// Reckless Behavior — Whenever Beckett Mariner becomes tapped, put a promotion counter on her. Then if there are three or more promotion counters on her, remove those counters and she deals 2 damage to each opponent.
pub fn card() -> CardDefinition {
    let promotion = || named("promotion");
    let counters = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(promotion()),
    };
    CardDefinition::creature(
        BECKETT_MARINER_IMPETUOUS_ENSIGN,
        "Beckett Mariner, Impetuous Ensign",
        "{1}{R}",
        &["Human", "Officer"],
        2,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![],
            Effect::seq(vec![
                put_counters(Objects::This, promotion(), 1),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: counters(),
                        n: 3,
                    },
                    Effect::seq(vec![
                        Effect::RemoveCounters {
                            from: Objects::This,
                            counter: promotion(),
                            count: counters(),
                        },
                        damage_each_opponent(2),
                    ]),
                ),
            ]),
        )
        .with_text("Reckless Behavior — Whenever Beckett Mariner becomes tapped, put a promotion counter on her. Then if there are three or more promotion counters on her, remove those counters and she deals 2 damage to each opponent."),
    )
}
