use crate::helpers::*;
use crate::ids::DAWN_OF_A_NEW_AGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dawn of a New Age: This enchantment enters with a hope counter on it for each creature you control.
// At the beginning of your end step, remove a hope counter from this enchantment. If you do, draw a card. Then if this enchantment has no hope counters on it, sacrifice it and you gain 4 life.
pub fn card() -> CardDefinition {
    let hope = || named("hope");
    CardDefinition::enchantment(DAWN_OF_A_NEW_AGE, "Dawn of a New Age", "{1}{W}")
    // Rule 614.1c: counted as it enters.
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: hope(),
        count: count(creatures_you_control()),
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::seq(vec![
                Effect::RemoveCounters {
                    from: Objects::This,
                    counter: hope(),
                    count: Amount::Fixed(1),
                }
                .named("removed"),
                // "If you do": a counter was removed.
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("removed"),
                        n: 1,
                    },
                    Effect::draw(1),
                ),
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Counters(hope()),
                        },
                        n: 0,
                    },
                    Effect::seq(vec![
                        Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
                        Effect::GainLife {
                            player: PlayerRef::Controller,
                            amount: Amount::Fixed(4),
                        },
                    ]),
                ),
            ]),
        )
        .with_text("At the beginning of your end step, remove a hope counter from this enchantment. If you do, draw a card. Then if this enchantment has no hope counters on it, sacrifice it and you gain 4 life."),
    )
}
