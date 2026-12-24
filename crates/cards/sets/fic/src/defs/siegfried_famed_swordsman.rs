use crate::helpers::*;
use crate::ids::SIEGFRIED_FAMED_SWORDSMAN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;

// Siegfried, Famed Swordsman: Menace
// When Siegfried enters, mill three cards. Then put X +1/+1 counters on Siegfried, where X is twice the number of creature cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SIEGFRIED_FAMED_SWORDSMAN, "Siegfried, Famed Swordsman", "{3}{B}", &["Human", "Warrior", "Rogue"], 2, 2)
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(3),
            },
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Scaled(Box::new(count(creature_card_in_your_graveyard())), 2),
            },
        ]))
        .with_text("When Siegfried enters, mill three cards. Then put X +1/+1 counters on Siegfried, where X is twice the number of creature cards in your graveyard."),
    )
}
