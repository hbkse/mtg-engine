use crate::helpers::*;
use crate::ids::RAINVEIL_REJUVENATOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, PlayerRef, Quantity};
use mtg_engine_core::mana::ManaType::Green;

// Rainveil Rejuvenator: When this creature enters, you may mill three cards. (You may put the top three cards of your library into your graveyard.)
// {T}: Add an amount of {G} equal to this creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAINVEIL_REJUVENATOR,
        "Rainveil Rejuvenator",
        "{3}{G}",
        &["Elephant", "Druid"],
        2,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(3),
            }),
        })
        .with_text("When this creature enters, you may mill three cards."),
    )
    .with_ability(tap_mana_ability(Effect::produce(
        ManaProduce::ChoiceCounted {
            options: vec![Green],
            count: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Power,
            },
        },
    )))
}
