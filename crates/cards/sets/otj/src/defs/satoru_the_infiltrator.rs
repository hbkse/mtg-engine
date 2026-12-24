use crate::ids::SATORU_THE_INFILTRATOR;
use mtg_engine_core::ability::{Ability, Keyword::Menace, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Satoru, the Infiltrator: Menace
// Whenever Satoru and/or one or more other nontoken creatures you control enter, if none of them were cast or no mana was spent to cast them, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SATORU_THE_INFILTRATOR,
        "Satoru, the Infiltrator",
        "{U}{B}",
        &["Human", "Ninja", "Rogue"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Menace])
    .with_ability(
        // Rules 603.2c / 603.4: once for creatures entering together, if
        // the mana spent to cast them (0 for one that wasn't cast, 601.2h)
        // totals 0.
        Ability::triggered_if(
            Trigger::OneOrMore(EventFilter::enters(
                ObjectFilter::creature().you_control().any_of(vec![
                    ObjectFilter::permanent().this(),
                    ObjectFilter::permanent().token(false),
                ]),
            )),
            Condition::AmountEquals {
                amount: Amount::Aggregate {
                    over: Objects::named("them"),
                    what: Aggregate::TotalManaSpentToCast,
                },
                n: 0,
            },
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever Satoru and/or one or more other nontoken creatures you control enter, if none of them were cast or no mana was spent to cast them, draw a card."),
    )
}
