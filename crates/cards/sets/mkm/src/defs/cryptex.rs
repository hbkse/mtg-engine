use crate::helpers::*;
use crate::ids::CRYPTEX;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::object::CounterKind;

// Cryptex: {T}, Collect evidence 3: Add one mana of any color. Put an unlock counter on this artifact. (To collect evidence 3, exile cards with total mana value 3 or greater from your graveyard.)
// Sacrifice this artifact: Surveil 3, then draw three cards. Activate only if this artifact has five or more unlock counters on it.
pub fn card() -> CardDefinition {
    let unlock = || CounterKind::Named("unlock".to_string());
    CardDefinition::artifact(CRYPTEX, "Cryptex", "{2}")
        // Rules 605.1a / 701.59a: a mana ability whose cost collects
        // evidence (named in the action that activates it).
        .with_ability(mana_ability(
            vec![Cost::Tap, Cost::collect_evidence(3)],
            Effect::seq(vec![
                Effect::produce(ManaProduce::Choice {
                    options: all_colors(),
                    count: 1,
                }),
                Effect::PutCounters {
                    on: Objects::This,
                    counter: unlock(),
                    count: Amount::Fixed(1),
                },
            ]),
        ))
        .with_ability(
            activated(
                vec![Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![Effect::Surveil(Amount::Fixed(3)), Effect::draw(3)]),
                false,
                false,
                Some(Condition::AmountAtLeast {
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(unlock()),
                    },
                    n: 5,
                }),
            )
            .with_text("Sacrifice this artifact: Surveil 3, then draw three cards. Activate only if this artifact has five or more unlock counters on it."),
        )
}
