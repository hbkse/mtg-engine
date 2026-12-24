use crate::ids::FORERUNNER_OF_THE_EMPIRE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Forerunner of the Empire: When this creature enters, you may search your library for a Dinosaur card, reveal it, then shuffle and put that card on top.
// Whenever a Dinosaur you control enters, you may have this creature deal 1 damage to each creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FORERUNNER_OF_THE_EMPIRE,
        "Forerunner of the Empire",
        "{3}{R}",
        &["Human", "Soldier"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::search_library(
                    ObjectFilter::card_in_library().subtype("Dinosaur"),
                    1,
                    CardDestination::TopOfLibrary,
                )),
            },
        )
        .with_text("When this creature enters, you may search your library for a Dinosaur card, reveal it, then shuffle and put that card on top."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().subtype("Dinosaur").you_control()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Each(ObjectFilter::creature()),
                    amount: Amount::Fixed(1),
                }),
            },
        )
        .with_text("Whenever a Dinosaur you control enters, you may have this creature deal 1 damage to each creature."),
    )
}
