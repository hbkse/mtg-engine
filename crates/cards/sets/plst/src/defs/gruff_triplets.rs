use crate::ids::GRUFF_TRIPLETS;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Gruff Triplets: Trample
// When this creature enters, if it isn't a token, create two tokens that are copies of it.
// When this creature dies, put a number of +1/+1 counters equal to its power on each creature you control named Gruff Triplets.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRUFF_TRIPLETS,
        "Gruff Triplets",
        "{3}{G}{G}{G}",
        &["Satyr", "Warrior"],
        3,
        3,
    )
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Not(Box::new(Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent().token(true),
            })),
            vec![],
            Effect::CreateTokenCopies {
                attached_to: None,
                tapped: false,
                of: Objects::This,
                count: Amount::Fixed(2),
                extra: vec![],
                extra_subtypes: vec![],
                player: None,
                except: Default::default(),
},
        )
        .with_text("When this creature enters, if it isn't a token, create two tokens that are copies of it."),
    )
    .with_ability(
        Ability::when_dies(Effect::PutCounters {
            on: Objects::Matching(ObjectFilter::creature().named("Gruff Triplets").you_control()),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Power,
            },
        })
        .with_text("When this creature dies, put a number of +1/+1 counters equal to its power on each creature you control named Gruff Triplets."),
    )
}
