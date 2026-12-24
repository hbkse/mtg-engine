use crate::ids::PUTRID_CYCLOPS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Putrid Cyclops: When this creature enters, scry 1, then reveal the top card of your library. This creature gets -X/-X until end of turn, where X is that card's mana value. (To scry 1, look at the top card of your library, then you may put that card on the bottom.)
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    let minus_x = || {
        Amount::Scaled(
            Box::new(Amount::Quantity {
                of: top(),
                what: Quantity::ManaValue,
            }),
            -1,
        )
    };
    CardDefinition::creature(
        PUTRID_CYCLOPS,
        "Putrid Cyclops",
        "{2}{B}",
        &["Zombie", "Cyclops"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::scry(1),
            Effect::Reveal(top()),
            // Rule 608.2h: X is the revealed card's mana value.
            Effect::Pump {
                what: Objects::This,
                power: minus_x(),
                toughness: minus_x(),
            },
        ]))
        .with_text("When this creature enters, scry 1, then reveal the top card of your library. This creature gets -X/-X until end of turn, where X is that card's mana value."),
    )
}
