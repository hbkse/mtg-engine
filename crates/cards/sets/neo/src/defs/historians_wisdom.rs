use crate::ids::HISTORIANS_WISDOM;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Historian's Wisdom: Enchant artifact or creature
// When this Aura enters, if enchanted permanent is a creature with the greatest power among creatures on the battlefield, draw a card.
// As long as enchanted permanent is a creature, it gets +2/+1.
pub fn card() -> CardDefinition {
    let is_creature = || Condition::Matches {
        what: Objects::Attached,
        filter: ObjectFilter::creature(),
    };
    CardDefinition::aura(
        HISTORIANS_WISDOM,
        "Historian's Wisdom",
        "{2}{G}",
        ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Creature]),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            // Rule 603.4: judged on entering and again on resolution. "The
            // greatest power": no creature has more (ties count).
            Condition::All(vec![
                is_creature(),
                Condition::AmountAtLeast {
                    amount: Amount::Minus(
                        Box::new(Amount::Quantity {
                            of: Objects::Attached,
                            what: Quantity::Power,
                        }),
                        Box::new(Amount::Aggregate {
                            over: Objects::Matching(ObjectFilter::creature()),
                            what: Aggregate::GreatestPower,
                        }),
                    ),
                    n: 0,
                },
            ]),
            vec![],
            Effect::draw(1),
        )
        .with_text("When this Aura enters, if enchanted permanent is a creature with the greatest power among creatures on the battlefield, draw a card."),
    )
    .with_ability(Ability::as_long_as(
        is_creature(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(1),
        },
    ))
}
