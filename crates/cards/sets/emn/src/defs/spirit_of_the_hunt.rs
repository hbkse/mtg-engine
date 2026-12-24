use crate::helpers::*;
use crate::ids::SPIRIT_OF_THE_HUNT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::Predicate;

// Spirit of the Hunt: Flash
// When this creature enters, each other creature you control that's a Wolf or a Werewolf gets +0/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIRIT_OF_THE_HUNT,
        "Spirit of the Hunt",
        "{1}{G}{G}",
        &["Wolf", "Spirit"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::when_enters(Effect::Pump {
            what: Objects::Matching(
                creatures_you_control()
                    .other()
                    .with(Predicate::Subtype(vec!["Wolf".into(), "Werewolf".into()])),
            ),
            power: Amount::Fixed(0),
            toughness: Amount::Fixed(3),
        })
        .with_text("When this creature enters, each other creature you control that's a Wolf or a Werewolf gets +0/+3 until end of turn."),
    )
}
