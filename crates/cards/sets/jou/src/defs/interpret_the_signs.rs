use crate::ids::INTERPRET_THE_SIGNS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Interpret the Signs: Scry 3, then reveal the top card of your library. Draw cards equal to that card's mana value.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::sorcery(INTERPRET_THE_SIGNS, "Interpret the Signs", "{5}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::scry(3),
            Effect::Reveal(top()),
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::Quantity {
                    of: top(),
                    what: Quantity::ManaValue,
                },
            },
        ]),
    )
}
