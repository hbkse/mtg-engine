use crate::helpers::*;
use crate::ids::WEATHERLIGHT_COMPLEATED;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CharacteristicChanges, Condition, Effect, Objects, Quantity,
};
use mtg_engine_core::target::ObjectFilter;

// Weatherlight Compleated: Flying
// As long as Weatherlight Compleated has four or more phyresis counters on it, it's a Phyrexian creature in addition to its other types.
// Whenever a creature you control dies, put a phyresis counter on Weatherlight Compleated. Then draw a card if it has seven or more phyresis counters on it. If it doesn't, scry 1.
pub fn card() -> CardDefinition {
    let phyresis = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(named("phyresis")),
    };
    CardDefinition::artifact(WEATHERLIGHT_COMPLEATED, "Weatherlight Compleated", "{2}")
        .legendary()
        .with_subtypes(&["Vehicle"])
        .with_pt(5, 5)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::as_long_as(
            Condition::AmountAtLeast {
                amount: phyresis(),
                n: 4,
            },
            StaticAbility::SetCharacteristics {
                filter: ObjectFilter::attached_self(),
                changes: CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    add_subtypes: vec!["Phyrexian".into()],
                    ..Default::default()
                },
            },
        ))
        .with_ability(
            Ability::triggered(
                Trigger::dies(creatures_you_control()),
                vec![],
                Effect::seq(vec![
                    put_counters(Objects::This, named("phyresis"), 1),
                    Effect::if_else(
                        Condition::AmountAtLeast {
                            amount: phyresis(),
                            n: 7,
                        },
                        Effect::draw(1),
                        Effect::scry(1),
                    ),
                ]),
            )
            .with_text("Whenever a creature you control dies, put a phyresis counter on Weatherlight Compleated. Then draw a card if it has seven or more phyresis counters on it. If it doesn't, scry 1."),
        )
}
