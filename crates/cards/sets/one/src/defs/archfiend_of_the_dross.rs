use crate::helpers::*;
use crate::ids::ARCHFIEND_OF_THE_DROSS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Archfiend of the Dross: Flying
// This creature enters with four oil counters on it.
// At the beginning of your upkeep, remove an oil counter from this creature. Then if it has no oil counters on it, you lose the game.
// Whenever a creature an opponent controls dies, its controller loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCHFIEND_OF_THE_DROSS,
        "Archfiend of the Dross",
        "{2}{B}{B}",
        &["Phyrexian", "Demon"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: oil(),
        count: Amount::Fixed(4),
        condition: None,
    }))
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
                        amount: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Counters(oil()),
                        },
                        n: 0,
                    },
                    Effect::LoseGame {
                        player: PlayerRef::Controller,
                    },
                ),
            ]),
        )
        .with_text("At the beginning of your upkeep, remove an oil counter from this creature. Then if it has no oil counters on it, you lose the game."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(opponents_creature()),
            vec![],
            lose(2, PlayerRef::Triggering),
        )
        .with_text("Whenever a creature an opponent controls dies, its controller loses 2 life."),
    )
}
