use crate::helpers::*;
use crate::ids::PRIZE_PIG;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};

// Prize Pig: Whenever you gain life, put that many ribbon counters on this creature. Then if there are three or more ribbon counters on this creature, remove those counters and untap it.
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    let ribbons = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(named("ribbon")),
    };
    CardDefinition::creature(PRIZE_PIG, "Prize Pig", "{1}{G}", &["Boar"], 0, 3)
        .with_ability(
            Ability::triggered(
                Trigger::gains_life(Who::You, false),
                vec![],
                Effect::seq(vec![
                    Effect::PutCounters {
                        on: Objects::This,
                        counter: named("ribbon"),
                        count: Amount::EventAmount,
                    },
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: ribbons(),
                            n: 3,
                        },
                        Effect::seq(vec![
                            Effect::RemoveCounters {
                                from: Objects::This,
                                counter: named("ribbon"),
                                count: ribbons(),
                            },
                            Effect::Untap(Objects::This),
                        ]),
                    ),
                ]),
            )
            .with_text("Whenever you gain life, put that many ribbon counters on this creature. Then if there are three or more ribbon counters on this creature, remove those counters and untap it."),
        )
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
}
