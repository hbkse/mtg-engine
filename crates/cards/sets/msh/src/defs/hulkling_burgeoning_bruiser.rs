use crate::helpers::*;
use crate::ids::HULKLING_BURGEONING_BRUISER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};

// Hulkling, Burgeoning Bruiser: Vigilance
// Whenever another creature you control enters, if it has greater power or toughness than Hulkling, put a +1/+1 counter on Hulkling.
pub fn card() -> CardDefinition {
    // "Greater [quantity] than Hulkling": the entering creature minus
    // Hulkling's is at least 1.
    let greater = |what: Quantity| Condition::AmountAtLeast {
        amount: Amount::Minus(
            Box::new(Amount::Quantity {
                of: Objects::Triggering,
                what: what.clone(),
            }),
            Box::new(Amount::Quantity {
                of: Objects::This,
                what,
            }),
        ),
        n: 1,
    };
    CardDefinition::creature(
        HULKLING_BURGEONING_BRUISER,
        "Hulkling, Burgeoning Bruiser",
        "{2}{G}",
        &["Kree", "Skrull", "Hero"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    // Rule 603.4: an intervening "if" clause.
    .with_ability(
        Ability::triggered_if(
            another_creature_enters(),
            Condition::Any(vec![greater(Quantity::Power), greater(Quantity::Toughness)]),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever another creature you control enters, if it has greater power or toughness than Hulkling, put a +1/+1 counter on Hulkling."),
    )
}
