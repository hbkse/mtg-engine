use crate::helpers::*;
use crate::ids::CHROME_HOST_SEEDSHARK;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};

// Chrome Host Seedshark: Flying
// Whenever you cast a noncreature spell, incubate X, where X is that spell's mana value. (Create an Incubator token with X +1/+1 counters on it and "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHROME_HOST_SEEDSHARK,
        "Chrome Host Seedshark",
        "{2}{U}",
        &["Phyrexian", "Shark"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, noncreature_spell()),
            vec![],
            Effect::incubate(Amount::Quantity {
                of: Objects::Triggering,
                what: Quantity::ManaValue,
            }),
        )
        .with_text("Whenever you cast a noncreature spell, incubate X, where X is that spell's mana value."),
    )
}
